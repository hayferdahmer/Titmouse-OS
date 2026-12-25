use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const KERNEL_ELF: &str = "target/x86_64-unknown-none/debug/kernel";
const ISO_PATH: &str = "target/titmouse-uefi.iso";
const LIMINE_DIR: &str = "tools/limine";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TaskCommand {
    Verify,
    CheckKernel,
    TestHost,
    BuildImage,
    QemuSmoke,
    Help,
    Missing,
    Unknown,
}

fn main() -> ExitCode {
    let argument = std::env::args().nth(1);

    match parse_command(argument.as_deref()) {
        TaskCommand::Verify => verify(),
        TaskCommand::CheckKernel => build_kernel(),
        TaskCommand::TestHost => run_cargo(&["test", "--locked", "--workspace"]),
        TaskCommand::BuildImage => build_image(),
        TaskCommand::QemuSmoke => qemu_smoke(),
        TaskCommand::Help => {
            print_help();
            ExitCode::SUCCESS
        }
        TaskCommand::Missing => {
            print_help();
            ExitCode::FAILURE
        }
        TaskCommand::Unknown => {
            eprintln!(
                "Unknown xtask command: {}",
                argument.as_deref().unwrap_or_default()
            );
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn parse_command(argument: Option<&str>) -> TaskCommand {
    match argument {
        Some("verify") => TaskCommand::Verify,
        Some("check-kernel") => TaskCommand::CheckKernel,
        Some("test-host") => TaskCommand::TestHost,
        Some("build-image") => TaskCommand::BuildImage,
        Some("qemu-smoke") => TaskCommand::QemuSmoke,
        Some("help") => TaskCommand::Help,
        None => TaskCommand::Missing,
        Some(_) => TaskCommand::Unknown,
    }
}

fn verify() -> ExitCode {
    let checks: [&[&str]; 2] = [
        &["fmt", "--all", "--", "--check"],
        &["test", "--locked", "--workspace"],
    ];

    for args in checks {
        let result = run_cargo(args);
        if result != ExitCode::SUCCESS {
            return result;
        }
    }

    let kernel_result = build_kernel();
    if kernel_result != ExitCode::SUCCESS {
        return kernel_result;
    }

    println!("M1_KERNEL_ELF_BUILD_OK");
    ExitCode::SUCCESS
}

fn build_kernel() -> ExitCode {
    let mut args = vec!["build", "--locked", "-p", "kernel", "--bin", "kernel"];
    let features = std::env::var("TITMOUSE_KERNEL_FEATURES").ok();
    if let Some(features) = features.as_deref().filter(|value| !value.is_empty()) {
        args.push("--features");
        args.push(features);
    }
    args.extend(["--target", "x86_64-unknown-none"]);
    let build_result = run_cargo(&args);
    if build_result != ExitCode::SUCCESS {
        return build_result;
    }

    let elf_result = verify_kernel_elf();
    if elf_result != ExitCode::SUCCESS {
        return elf_result;
    }

    let entry_result = verify_kernel_entry();
    if entry_result != ExitCode::SUCCESS {
        return entry_result;
    }

    verify_trap_entry()
}

fn verify_kernel_elf() -> ExitCode {
    let header = match Command::new("readelf").args(["-hW", KERNEL_ELF]).output() {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).into_owned()
        }
        Ok(output) => {
            eprintln!(
                "readelf -hW failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            return ExitCode::FAILURE;
        }
        Err(error) => {
            eprintln!("failed to execute readelf: {error}");
            return ExitCode::FAILURE;
        }
    };

    let entry = header
        .lines()
        .find(|line| line.trim_start().starts_with("Entry point address:"))
        .and_then(|line| line.split_whitespace().last());

    let Some(entry) = entry.filter(|address| address.starts_with("0xffffffff8")) else {
        eprintln!("kernel ELF entry is not in the expected higher-half window: {entry:?}");
        return ExitCode::FAILURE;
    };

    let sections = match Command::new("readelf").args(["-SW", KERNEL_ELF]).output() {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).into_owned()
        }
        Ok(output) => {
            eprintln!(
                "readelf -SW failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            return ExitCode::FAILURE;
        }
        Err(error) => {
            eprintln!("failed to execute readelf: {error}");
            return ExitCode::FAILURE;
        }
    };

    if !sections.contains(".limine_requests") {
        eprintln!("kernel ELF is missing the retained .limine_requests output section");
        return ExitCode::FAILURE;
    }

    let program_headers = match Command::new("readelf").args(["-lW", KERNEL_ELF]).output() {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).into_owned()
        }
        Ok(output) => {
            eprintln!(
                "readelf -lW failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            return ExitCode::FAILURE;
        }
        Err(error) => {
            eprintln!("failed to execute readelf: {error}");
            return ExitCode::FAILURE;
        }
    };

    let load_segments: Vec<&str> = program_headers
        .lines()
        .filter(|line| line.trim_start().starts_with("LOAD "))
        .collect();

    let first_segment_is_rw = load_segments
        .first()
        .is_some_and(|line| line.split_whitespace().any(|field| field == "RW"));
    let has_rx_segment = load_segments.iter().any(|line| line.contains("R E"));
    let has_read_only_segment = load_segments
        .iter()
        .any(|line| line.split_whitespace().any(|field| field == "R") && !line.contains("R E"));
    let has_writable_executable_segment = load_segments.iter().any(|line| {
        line.contains("W E")
            || line
                .split_whitespace()
                .any(|field| field.contains('W') && field.contains('E'))
    });

    if load_segments.len() < 3
        || !first_segment_is_rw
        || !has_rx_segment
        || !has_read_only_segment
        || has_writable_executable_segment
    {
        eprintln!("kernel ELF PT_LOAD permissions do not match the expected RW / RX / R split");
        eprintln!("{program_headers}");
        return ExitCode::FAILURE;
    }

    println!("ELF entry: {entry}");
    println!("ELF PT_LOAD segments:");
    for segment in load_segments {
        println!("{segment}");
    }
    println!("M1_ELF_LAYOUT_OK");
    ExitCode::SUCCESS
}

fn disassemble_symbol(symbol: &str) -> Result<String, String> {
    let symbol_argument = format!("--disassemble={symbol}");
    let output = Command::new("objdump")
        .args(["-d", "-Mintel", &symbol_argument, KERNEL_ELF])
        .output()
        .map_err(|error| format!("failed to execute objdump: {error}"))?;

    if !output.status.success() {
        return Err(format!(
            "objdump failed for {symbol}: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let output = String::from_utf8_lossy(&output.stdout).to_ascii_lowercase();
    let normalized = output
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join("\n");
    Ok(normalized)
}

fn contains_in_order(disassembly: &str, instructions: &[&str]) -> bool {
    let mut cursor = 0;
    for instruction in instructions {
        let Some(relative) = disassembly[cursor..].find(instruction) else {
            return false;
        };
        cursor += relative + instruction.len();
    }
    true
}

fn verify_kernel_entry() -> ExitCode {
    let entry = match disassemble_symbol("titmouse_entry") {
        Ok(disassembly) => disassembly,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };

    let symbol_address = entry
        .split_once("<titmouse_entry>:")
        .and_then(|(header, _)| header.split_whitespace().last())
        .and_then(|address| u64::from_str_radix(address.trim_start_matches("0x"), 16).ok());
    let elf_header = match Command::new("readelf").args(["-hW", KERNEL_ELF]).output() {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).into_owned()
        }
        Ok(output) => {
            eprintln!(
                "readelf failed while verifying the entry symbol: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            return ExitCode::FAILURE;
        }
        Err(error) => {
            eprintln!("failed to execute readelf while verifying entry symbol: {error}");
            return ExitCode::FAILURE;
        }
    };
    let elf_entry_address = elf_header
        .lines()
        .find(|line| line.trim_start().starts_with("Entry point address:"))
        .and_then(|line| line.split_whitespace().last())
        .and_then(|address| u64::from_str_radix(address.trim_start_matches("0x"), 16).ok());
    if symbol_address.is_none() || symbol_address != elf_entry_address {
        eprintln!("ELF entry address does not resolve to titmouse_entry");
        eprintln!("symbol={symbol_address:?}, ELF={elf_entry_address:?}");
        return ExitCode::FAILURE;
    }

    let first_instruction_line = entry
        .split_once("<titmouse_entry>:")
        .and_then(|(_, body)| body.lines().find(|line| !line.trim().is_empty()));
    if !first_instruction_line.is_some_and(|line| line.contains("mov rdi,rsp")) {
        eprintln!("titmouse_entry must capture the original RSP in RDI as its first instruction");
        eprintln!("{entry}");
        return ExitCode::FAILURE;
    }

    let expected_entry = [
        "mov rdi,rsp",
        "cli",
        "mov rax,rsp",
        "and rax,0xf",
        "cmp rax,0x8",
        "jne",
        "sub rsp,0x8",
        "cld",
        "call",
    ];
    if !contains_in_order(&entry, &expected_entry) {
        eprintln!("titmouse_entry violates the original-RSP capture or SysV alignment contract");
        eprintln!("{entry}");
        return ExitCode::FAILURE;
    }

    let bad_stack = match disassemble_symbol("titmouse_bad_stack") {
        Ok(disassembly) => disassembly,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let uart_contract = [
        "cli",
        "cld",
        "mov dx,0x3fb",
        "mov al,0x3",
        "out dx,al",
        "mov dx,0x3f9",
        "xor al,al",
        "out dx,al",
        "mov dx,0x3fb",
        "mov al,0x80",
        "out dx,al",
        "mov dx,0x3f8",
        "mov al,0x1",
        "out dx,al",
        "mov dx,0x3f9",
        "xor al,al",
        "out dx,al",
        "mov dx,0x3fb",
        "mov al,0x3",
        "out dx,al",
        "mov dx,0x3fa",
        "mov al,0xc7",
        "out dx,al",
        "mov dx,0x3fc",
        "mov al,0xb",
        "out dx,al",
        "mov ecx,0xf4240",
        "mov dx,0x3fd",
        "in al,dx",
        "test al,0x20",
        "mov dx,0x3f8",
        "out dx,al",
        "hlt",
        "jmp",
    ];
    if !contains_in_order(&bad_stack, &uart_contract)
        || bad_stack.contains("rsp")
        || bad_stack.contains("push")
        || bad_stack.contains("pop")
        || bad_stack.contains("call")
    {
        eprintln!(
            "bad-stack diagnostic must be stackless, bounded, and use the DLAB-safe COM1 sequence"
        );
        eprintln!("{bad_stack}");
        return ExitCode::FAILURE;
    }

    let serial_source = match fs::read_to_string("kernel/src/serial.rs") {
        Ok(source) => source,
        Err(error) => {
            eprintln!("cannot read kernel/src/serial.rs for UART contract verification: {error}");
            return ExitCode::FAILURE;
        }
    };
    let serial_init_contract = [
        "outb(LINE_CONTROL, 0x03);",
        "outb(INTERRUPT_ENABLE, 0x00);",
        "outb(LINE_CONTROL, 0x80);",
        "outb(DATA, 0x01);",
        "outb(INTERRUPT_ENABLE, 0x00);",
        "outb(LINE_CONTROL, 0x03);",
        "outb(FIFO_CONTROL, 0xc7);",
        "outb(MODEM_CONTROL, 0x0b);",
    ];
    if !contains_in_order(&serial_source, &serial_init_contract)
        || !serial_source.contains("const UART_TIMEOUT_ITERATIONS: usize = 1_000_000;")
        || !serial_source.contains("0..UART_TIMEOUT_ITERATIONS")
    {
        eprintln!(
            "serial.rs must remain synchronized with the DLAB-safe assembly UART path and timeout contract"
        );
        return ExitCode::FAILURE;
    }

    let linker_result = verify_linker_section_symbols();
    if linker_result != ExitCode::SUCCESS {
        return linker_result;
    }

    println!("M1_ENTRY_TRAMPOLINE_DISASSEMBLY_OK");
    ExitCode::SUCCESS
}

fn verify_linker_section_symbols() -> ExitCode {
    let output = match Command::new("nm").args(["-n", KERNEL_ELF]).output() {
        Ok(output) if output.status.success() => output,
        Ok(output) => {
            eprintln!(
                "nm failed while verifying linker symbols: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            return ExitCode::FAILURE;
        }
        Err(error) => {
            eprintln!("failed to execute nm while verifying linker symbols: {error}");
            return ExitCode::FAILURE;
        }
    };

    let mut symbols = std::collections::BTreeMap::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let mut fields = line.split_whitespace();
        let (Some(address), Some(_kind), Some(name)) =
            (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        if let Ok(address) = u64::from_str_radix(address, 16) {
            symbols.insert(name.to_owned(), address);
        }
    }

    let required = [
        "__kernel_image_start",
        "__limine_requests_start",
        "__limine_requests_end",
        "__kernel_text_start",
        "__kernel_text_end",
        "__kernel_rodata_start",
        "__kernel_rodata_end",
        "__kernel_data_start",
        "__kernel_data_end",
        "__kernel_bss_start",
        "__kernel_bss_end",
        "__kernel_image_end",
    ];
    if let Some(missing) = required
        .iter()
        .find(|name| !symbols.contains_key::<str>(*name))
    {
        eprintln!("missing linker boundary symbol: {missing}");
        return ExitCode::FAILURE;
    }

    let address = |name: &str| symbols[name];
    let ordered = [
        address("__kernel_image_start"),
        address("__limine_requests_start"),
        address("__limine_requests_end"),
        address("__kernel_text_start"),
        address("__kernel_text_end"),
        address("__kernel_rodata_start"),
        address("__kernel_rodata_end"),
        address("__kernel_data_start"),
        address("__kernel_data_end"),
        address("__kernel_bss_start"),
        address("__kernel_bss_end"),
        address("__kernel_image_end"),
    ];
    if !ordered.windows(2).all(|pair| pair[0] <= pair[1]) {
        eprintln!("linker section boundary symbols are not monotonically ordered");
        return ExitCode::FAILURE;
    }

    let page_aligned = [
        "__kernel_image_start",
        "__limine_requests_start",
        "__kernel_text_start",
        "__kernel_rodata_start",
        "__kernel_data_start",
        "__kernel_bss_start",
    ];
    if let Some(name) = page_aligned.iter().find(|name| address(name) & 0xfff != 0) {
        eprintln!("linker section start is not 4-KiB aligned: {name}");
        return ExitCode::FAILURE;
    }

    println!("M1_LINKER_SECTION_SYMBOLS_OK");
    ExitCode::SUCCESS
}

fn verify_trap_entry() -> ExitCode {
    let common = match disassemble_symbol("titmouse_common_trap_entry") {
        Ok(disassembly) => disassembly,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };

    let expected = [
        "push rax",
        "push rbx",
        "push rcx",
        "push rdx",
        "push rbp",
        "push rsi",
        "push rdi",
        "push r8",
        "push r9",
        "push r10",
        "push r11",
        "push r12",
        "push r13",
        "push r14",
        "push r15",
        "cld",
        "mov rdi,rsp",
        "call",
        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop r11",
        "pop r10",
        "pop r9",
        "pop r8",
        "pop rdi",
        "pop rsi",
        "pop rbp",
        "pop rdx",
        "pop rcx",
        "pop rbx",
        "pop rax",
        "add rsp,0x10",
        "iretq",
    ];

    if !contains_in_order(&common, &expected) || common.contains("and rsp") {
        eprintln!("common trap entry does not match the fixed-layout GPR/ABI/IRETQ contract");
        eprintln!("{common}");
        return ExitCode::FAILURE;
    }

    let cr2_contract = [
        "cld",
        "xor esi,esi",
        "cmp qword ptr [rsp+0x78],0xe",
        "jne",
        "mov rsi,cr2",
        "mov rdi,rsp",
        "call",
    ];
    if !contains_in_order(&common, &cr2_contract) {
        eprintln!("#PF CR2 must be captured in assembly before the Rust dispatch call");
        eprintln!("{common}");
        return ExitCode::FAILURE;
    }

    let no_error = match disassemble_symbol("titmouse_isr_3") {
        Ok(disassembly) => disassembly,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    if !contains_in_order(&no_error, &["push 0x0", "push 0x3", "jmp"]) {
        eprintln!("no-error-code #BP stub does not synthesize zero + vector");
        eprintln!("{no_error}");
        return ExitCode::FAILURE;
    }

    let error = match disassemble_symbol("titmouse_isr_14") {
        Ok(disassembly) => disassembly,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    if !contains_in_order(&error, &["push 0xe", "jmp"]) || error.contains("push 0x0") {
        eprintln!("hardware-error-code #PF stub has incorrect normalization");
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }

    let software_df = match disassemble_symbol("titmouse_isr_8_noerr") {
        Ok(disassembly) => disassembly,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    if !contains_in_order(&software_df, &["push 0x0", "push 0x8", "jmp"]) {
        eprintln!("software INT 8 test stub must use the no-error-code route");
        eprintln!("{software_df}");
        return ExitCode::FAILURE;
    }

    let double_fault = match disassemble_symbol("titmouse_isr_8") {
        Ok(disassembly) => disassembly,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    if !contains_in_order(&double_fault, &["push 0x8", "jmp"]) || double_fault.contains("push 0x0")
    {
        eprintln!("hardware #DF stub must preserve its hardware error-code slot");
        eprintln!("{double_fault}");
        return ExitCode::FAILURE;
    }

    let machine_check = match disassemble_symbol("titmouse_isr_18") {
        Ok(disassembly) => disassembly,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    if !machine_check.contains("cli")
        || !machine_check.contains("hlt")
        || machine_check.contains("call")
    {
        eprintln!("#MC must remain a dedicated assembly fail-stop path");
        eprintln!("{machine_check}");
        return ExitCode::FAILURE;
    }

    println!("M1_TRAP_ENTRY_DISASSEMBLY_OK");
    ExitCode::SUCCESS
}

fn build_image() -> ExitCode {
    if build_kernel() != ExitCode::SUCCESS {
        return ExitCode::FAILURE;
    }

    let limine = Path::new(LIMINE_DIR);
    let required = ["BOOTX64.EFI", "limine-uefi-cd.bin", "3RDPARTY.md"];
    for name in required {
        if !limine.join(name).is_file() {
            eprintln!(
                "missing verified Limine input: {} (run the pinned Limine preparation step first)",
                limine.join(name).display()
            );
            return ExitCode::FAILURE;
        }
    }

    let root = Path::new("target/boot-image/iso-root");
    let efi_boot = root.join("EFI/BOOT");
    let boot = root.join("boot");
    if let Err(error) = fs::remove_dir_all("target/boot-image") {
        if error.kind() != std::io::ErrorKind::NotFound {
            eprintln!("cannot clean boot staging directory: {error}");
            return ExitCode::FAILURE;
        }
    }
    if let Err(error) = fs::create_dir_all(&efi_boot).and_then(|_| fs::create_dir_all(&boot)) {
        eprintln!("cannot create boot staging directories: {error}");
        return ExitCode::FAILURE;
    }

    let copies = [
        (limine.join("BOOTX64.EFI"), efi_boot.join("BOOTX64.EFI")),
        (
            PathBuf::from("boot/limine.conf"),
            efi_boot.join("limine.conf"),
        ),
        (PathBuf::from(KERNEL_ELF), boot.join("kernel.elf")),
        (
            limine.join("limine-uefi-cd.bin"),
            boot.join("limine-uefi-cd.bin"),
        ),
        (limine.join("3RDPARTY.md"), root.join("3RDPARTY.md")),
    ];

    for (source, destination) in copies {
        if let Err(error) = fs::copy(&source, &destination) {
            eprintln!(
                "failed to stage {} -> {}: {error}",
                source.display(),
                destination.display()
            );
            return ExitCode::FAILURE;
        }
    }

    if let Some(parent) = Path::new(ISO_PATH).parent() {
        if let Err(error) = fs::create_dir_all(parent) {
            eprintln!("cannot create ISO output directory: {error}");
            return ExitCode::FAILURE;
        }
    }

    let result = Command::new("xorriso")
        .args([
            "-as",
            "mkisofs",
            "-R",
            "-r",
            "-J",
            "--efi-boot",
            "boot/limine-uefi-cd.bin",
            "-efi-boot-part",
            "--efi-boot-image",
            "--protective-msdos-label",
            "target/boot-image/iso-root",
            "-o",
            ISO_PATH,
        ])
        .status();

    match result {
        Ok(status) if status.success() && Path::new(ISO_PATH).is_file() => {
            println!("UEFI image created: {ISO_PATH}");
            println!("M1_UEFI_IMAGE_OK");
            ExitCode::SUCCESS
        }
        Ok(status) => {
            eprintln!("xorriso failed with status: {status}");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("failed to execute xorriso: {error}");
            ExitCode::FAILURE
        }
    }
}

fn qemu_smoke() -> ExitCode {
    if !Path::new(ISO_PATH).is_file() {
        eprintln!("UEFI image not found; run cargo xtask build-image first");
        return ExitCode::FAILURE;
    }

    let code = match firmware_path(
        "TITMOUSE_OVMF_CODE",
        &[
            "/usr/share/OVMF/OVMF_CODE_4M.fd",
            "/usr/share/OVMF/OVMF_CODE.fd",
        ],
    ) {
        Some(path) => path,
        None => {
            eprintln!("OVMF_CODE firmware not found; set TITMOUSE_OVMF_CODE");
            return ExitCode::FAILURE;
        }
    };
    let vars_template = match firmware_path(
        "TITMOUSE_OVMF_VARS",
        &[
            "/usr/share/OVMF/OVMF_VARS_4M.fd",
            "/usr/share/OVMF/OVMF_VARS.fd",
        ],
    ) {
        Some(path) => path,
        None => {
            eprintln!("OVMF_VARS template not found; set TITMOUSE_OVMF_VARS");
            return ExitCode::FAILURE;
        }
    };

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let run_dir = PathBuf::from(format!("target/test-artifacts/qemu-{nonce}"));
    if let Err(error) = fs::create_dir_all(&run_dir) {
        eprintln!("cannot create QEMU artifact directory: {error}");
        return ExitCode::FAILURE;
    }

    let vars = run_dir.join("OVMF_VARS.fd");
    let serial = run_dir.join("serial.log");
    if let Err(error) = fs::copy(&vars_template, &vars) {
        eprintln!("cannot create private OVMF_VARS copy: {error}");
        return ExitCode::FAILURE;
    }

    let serial_arg = format!("file:{}", serial.display());
    let code_arg = format!(
        "if=pflash,format=raw,unit=0,readonly=on,file={}",
        code.display()
    );
    let vars_arg = format!("if=pflash,format=raw,unit=1,file={}", vars.display());

    let spawn = Command::new("qemu-system-x86_64")
        .args([
            "-machine",
            "q35,accel=tcg",
            "-cpu",
            "qemu64",
            "-m",
            "256M",
            "-drive",
            &code_arg,
            "-drive",
            &vars_arg,
            "-cdrom",
            ISO_PATH,
            "-boot",
            "order=d",
            "-display",
            "none",
            "-monitor",
            "none",
            "-serial",
            &serial_arg,
            "-no-reboot",
            "-no-shutdown",
        ])
        .spawn();

    let mut child = match spawn {
        Ok(child) => child,
        Err(error) => {
            eprintln!("failed to start qemu-system-x86_64: {error}");
            return ExitCode::FAILURE;
        }
    };

    let result = wait_for_boot_markers(&mut child, &serial, Duration::from_secs(20));
    if let Err(error) = child.kill() {
        eprintln!("warning: failed to stop QEMU after smoke test: {error}");
    }
    if let Err(error) = child.wait() {
        eprintln!("warning: failed to reap QEMU process: {error}");
    }

    let log = fs::read_to_string(&serial)
        .unwrap_or_else(|error| format!("serial log could not be read: {error}"));
    println!("----- QEMU serial log: {} -----", serial.display());
    print!("{log}");
    println!("----- end serial log -----");

    let expected_fault = std::env::var("TITMOUSE_QEMU_EXPECT_FAULT").unwrap_or_default();
    match result {
        Ok(()) => {
            if expected_fault == "entry-bad-stack" {
                println!("M1_QEMU_ENTRY_BAD_STACK_OK");
            } else {
                println!("M1_QEMU_BOOT_OK");
            }
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("QEMU smoke test failed: {reason}");
            ExitCode::FAILURE
        }
    }
}

const PRE_EXCEPTION_MARKERS: [&str; 8] = [
    "TITMOUSE_ENTRY",
    "TITMOUSE_HHDM_OK",
    "TITMOUSE_PAGING_MODE_4LVL",
    "TITMOUSE_MEMMAP_OK",
    "TITMOUSE_GDT_OK",
    "TITMOUSE_TSS_OK",
    "TITMOUSE_IDT_OK",
    "TITMOUSE_FRAME_ALLOCATOR_OK",
];

const REQUIRED_BOOT_MARKERS: [&str; 9] = [
    "TITMOUSE_ENTRY",
    "TITMOUSE_HHDM_OK",
    "TITMOUSE_PAGING_MODE_4LVL",
    "TITMOUSE_MEMMAP_OK",
    "TITMOUSE_GDT_OK",
    "TITMOUSE_TSS_OK",
    "TITMOUSE_IDT_OK",
    "TITMOUSE_FRAME_ALLOCATOR_OK",
    "TITMOUSE_BOOT_OK",
];

fn boot_log_has_markers_for_fault(log: &str, fault: &str) -> bool {
    if fault == "entry-bad-stack" {
        return log.contains("TITMOUSE_ERROR:ENTRY_STACK_ALIGNMENT")
            && !log.contains("TITMOUSE_ENTRY")
            && !log.contains("TITMOUSE_BOOT_OK");
    }

    let base_markers_present = PRE_EXCEPTION_MARKERS
        .iter()
        .all(|marker| log.contains(marker));
    if !base_markers_present {
        return false;
    }

    match fault {
        "bp" => [
            "TITMOUSE_FAULT_TEST_BP_BEGIN",
            "TITMOUSE_EXCEPTION_BP",
            "TITMOUSE_FAULT_TEST_BP_OK",
            "TITMOUSE_BOOT_OK",
        ]
        .iter()
        .all(|marker| log.contains(marker)),
        "pf" => {
            [
                "TITMOUSE_FAULT_TEST_PF_BEGIN",
                "TITMOUSE_EXCEPTION_PF",
                "TITMOUSE_FAULT_TEST_PF_OK",
            ]
            .iter()
            .all(|marker| log.contains(marker))
                && !log.contains("TITMOUSE_FAULT_TEST_PF_NO_FAULT")
                && !log.contains("TITMOUSE_FAULT_TEST_PF_MISMATCH")
        }
        "df" => {
            [
                "TITMOUSE_DF_TEST_NP_GATE_NOT_PRESENT",
                "TITMOUSE_FAULT_TEST_DF_BEGIN",
                "TITMOUSE_EXCEPTION_DF",
                "TITMOUSE_FAULT_TEST_DF_OK",
            ]
            .iter()
            .all(|marker| log.contains(marker))
                && !log.contains("TITMOUSE_FAULT_TEST_DF_NO_DF")
                && !log.contains("TITMOUSE_FAULT_TEST_DF_MISMATCH")
        }
        _ => REQUIRED_BOOT_MARKERS
            .iter()
            .all(|marker| log.contains(marker)),
    }
}

fn boot_log_has_all_markers(log: &str) -> bool {
    let fault = std::env::var("TITMOUSE_QEMU_EXPECT_FAULT").unwrap_or_default();
    boot_log_has_markers_for_fault(log, &fault)
}

fn wait_for_boot_markers(
    child: &mut Child,
    serial: &Path,
    timeout: Duration,
) -> Result<(), String> {
    let started = Instant::now();
    let expected_fault = std::env::var("TITMOUSE_QEMU_EXPECT_FAULT").unwrap_or_default();
    loop {
        let log = fs::read_to_string(serial).unwrap_or_default();

        if expected_fault == "entry-bad-stack" {
            if log.contains("TITMOUSE_ERROR:ENTRY_STACK_ALIGNMENT") {
                if log.contains("TITMOUSE_ENTRY") || log.contains("TITMOUSE_BOOT_OK") {
                    return Err(
                        "bad-stack profile unexpectedly reached the Rust kernel entry".to_owned(),
                    );
                }
                return Ok(());
            }
            if log.contains("TITMOUSE_ENTRY") || log.contains("TITMOUSE_BOOT_OK") {
                return Err(
                    "bad-stack profile unexpectedly reached the Rust kernel entry".to_owned(),
                );
            }
        } else {
            if log.contains("TITMOUSE_ERROR:") || log.contains("TITMOUSE_PANIC:") {
                return Err("kernel emitted an error or panic marker".to_owned());
            }

            if boot_log_has_all_markers(&log) {
                return Ok(());
            }
        }

        if let Some(status) = child
            .try_wait()
            .map_err(|error| format!("cannot poll QEMU process: {error}"))?
        {
            return Err(format!(
                "QEMU exited before both kernel markers appeared (status: {status})"
            ));
        }

        if started.elapsed() >= timeout {
            return Err(format!(
                "TIMEOUT after {} seconds waiting for TITMOUSE_ENTRY and TITMOUSE_BOOT_OK",
                timeout.as_secs()
            ));
        }

        thread::sleep(Duration::from_millis(100));
    }
}

fn firmware_path(variable: &str, candidates: &[&str]) -> Option<PathBuf> {
    if let Some(value) = std::env::var_os(variable) {
        let path = PathBuf::from(value);
        return path.is_file().then_some(path);
    }

    candidates
        .iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
}

fn run_cargo(args: &[&str]) -> ExitCode {
    eprintln!("+ cargo {}", args.join(" "));
    match Command::new("cargo").args(args).status() {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(status) => {
            eprintln!("cargo exited with status: {status}");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("failed to execute cargo: {error}");
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!("Titmouse OS xtask");
    println!(
        "  cargo xtask verify       Formatting, host tests and freestanding kernel ELF checks"
    );
    println!("  cargo xtask test-host    Run workspace host tests");
    println!("  cargo xtask check-kernel Build and inspect the x86_64-unknown-none kernel ELF");
    println!("  cargo xtask build-image  Build the pinned Limine UEFI ISO");
    println!("  cargo xtask qemu-smoke   Boot the ISO with OVMF and require both UART markers");
}

#[cfg(test)]
mod tests {
    use super::{
        TaskCommand, boot_log_has_all_markers, boot_log_has_markers_for_fault, parse_command,
    };

    #[test]
    fn parses_supported_commands() {
        assert_eq!(parse_command(Some("verify")), TaskCommand::Verify);
        assert_eq!(
            parse_command(Some("check-kernel")),
            TaskCommand::CheckKernel
        );
        assert_eq!(parse_command(Some("test-host")), TaskCommand::TestHost);
        assert_eq!(parse_command(Some("build-image")), TaskCommand::BuildImage);
        assert_eq!(parse_command(Some("qemu-smoke")), TaskCommand::QemuSmoke);
        assert_eq!(parse_command(Some("help")), TaskCommand::Help);
    }

    #[test]
    fn qemu_boot_requires_memory_gdt_tss_idt_and_frame_allocator_markers() {
        let partial = "TITMOUSE_ENTRY\nTITMOUSE_HHDM_OK\nTITMOUSE_BOOT_OK\n";
        assert!(!boot_log_has_all_markers(partial));

        let complete = concat!(
            "TITMOUSE_ENTRY\n",
            "TITMOUSE_HHDM_OK offset=18446603336221196288\n",
            "TITMOUSE_PAGING_MODE_4LVL\n",
            "TITMOUSE_MEMMAP_OK entries=12 usable=4 allocatable_bytes=123456\n",
            "TITMOUSE_GDT_OK base=18446744071562067968 limit=55\n",
            "TITMOUSE_TSS_OK selector=40 ist1=18446744071562072064 ist2=18446744071562088448 ist3=18446744071562104832\n",
            "TITMOUSE_IDT_OK\n",
            "TITMOUSE_FRAME_ALLOCATOR_OK regions=4 managed=12000 free=12000 metadata=16777216\n",
            "TITMOUSE_BOOT_OK\n"
        );
        assert!(boot_log_has_markers_for_fault(complete, ""));
    }

    #[test]
    fn qemu_fault_profiles_require_the_expected_exception_markers() {
        let bp = concat!(
            "TITMOUSE_ENTRY\n",
            "TITMOUSE_HHDM_OK\n",
            "TITMOUSE_PAGING_MODE_4LVL\n",
            "TITMOUSE_MEMMAP_OK\n",
            "TITMOUSE_GDT_OK\n",
            "TITMOUSE_TSS_OK\n",
            "TITMOUSE_IDT_OK\n",
            "TITMOUSE_FRAME_ALLOCATOR_OK regions=4 managed=12000 free=12000 metadata=16777216\n",
            "TITMOUSE_FAULT_TEST_BP_BEGIN\n",
            "TITMOUSE_EXCEPTION_BP\n",
            "TITMOUSE_FAULT_TEST_BP_OK\n",
            "TITMOUSE_BOOT_OK\n"
        );
        assert!(boot_log_has_markers_for_fault(bp, "bp"));

        let pf = concat!(
            "TITMOUSE_ENTRY\n",
            "TITMOUSE_HHDM_OK\n",
            "TITMOUSE_PAGING_MODE_4LVL\n",
            "TITMOUSE_MEMMAP_OK\n",
            "TITMOUSE_GDT_OK\n",
            "TITMOUSE_TSS_OK\n",
            "TITMOUSE_IDT_OK\n",
            "TITMOUSE_FRAME_ALLOCATOR_OK regions=4 managed=12000 free=12000 metadata=16777216\n",
            "TITMOUSE_FAULT_TEST_PF_BEGIN\n",
            "TITMOUSE_EXCEPTION_PF\n",
            "TITMOUSE_FAULT_TEST_PF_OK\n"
        );
        assert!(boot_log_has_markers_for_fault(pf, "pf"));
        assert!(!boot_log_has_markers_for_fault(
            "TITMOUSE_FAULT_TEST_PF_BEGIN\nTITMOUSE_EXCEPTION_PF\nTITMOUSE_FAULT_TEST_PF_NO_FAULT\n",
            "pf"
        ));
    }

    #[test]
    fn qemu_bad_entry_stack_profile_requires_only_the_early_error_marker() {
        assert!(boot_log_has_markers_for_fault(
            "TITMOUSE_ERROR:ENTRY_STACK_ALIGNMENT\r\n",
            "entry-bad-stack"
        ));
        assert!(!boot_log_has_markers_for_fault(
            "TITMOUSE_ERROR:ENTRY_STACK_ALIGNMENT\r\nTITMOUSE_ENTRY\n",
            "entry-bad-stack"
        ));
        assert!(!boot_log_has_markers_for_fault(
            "TITMOUSE_ENTRY\nTITMOUSE_BOOT_OK\n",
            "entry-bad-stack"
        ));
    }

    #[test]
    fn qemu_double_fault_profile_requires_real_df_markers() {
        let df = concat!(
            "TITMOUSE_ENTRY\n",
            "TITMOUSE_HHDM_OK\n",
            "TITMOUSE_PAGING_MODE_4LVL\n",
            "TITMOUSE_MEMMAP_OK\n",
            "TITMOUSE_GDT_OK\n",
            "TITMOUSE_TSS_OK\n",
            "TITMOUSE_IDT_OK\n",
            "TITMOUSE_FRAME_ALLOCATOR_OK regions=4 managed=12000 free=12000 metadata=16777216\n",
            "TITMOUSE_DF_TEST_NP_GATE_NOT_PRESENT\n",
            "TITMOUSE_FAULT_TEST_DF_BEGIN\n",
            "TITMOUSE_EXCEPTION_DF error=0\n",
            "TITMOUSE_FAULT_TEST_DF_OK\n"
        );
        assert!(boot_log_has_markers_for_fault(df, "df"));
        assert!(!boot_log_has_markers_for_fault(
            "TITMOUSE_DF_TEST_NP_GATE_NOT_PRESENT\nTITMOUSE_FAULT_TEST_DF_BEGIN\nTITMOUSE_FAULT_TEST_DF_NO_DF\n",
            "df"
        ));
    }

    #[test]
    fn disassembly_contract_checker_requires_ordered_instructions() {
        assert!(super::contains_in_order(
            "push rax; push rbx; cld; mov rdi,rsp; call target; iretq",
            &[
                "push rax",
                "push rbx",
                "cld",
                "mov rdi,rsp",
                "call",
                "iretq",
            ]
        ));
        assert!(!super::contains_in_order(
            "push rbx; push rax; cld",
            &["push rax", "push rbx", "cld"]
        ));
    }

    #[test]
    fn distinguishes_missing_and_unknown_commands() {
        assert_eq!(parse_command(None), TaskCommand::Missing);
        assert_eq!(parse_command(Some("not-a-command")), TaskCommand::Unknown);
    }
}
