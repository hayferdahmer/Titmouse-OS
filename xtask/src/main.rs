use std::process::{Command, ExitCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TaskCommand {
    Verify,
    CheckKernel,
    TestHost,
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
    let build_result = run_cargo(&[
        "build",
        "--locked",
        "-p",
        "kernel",
        "--bin",
        "kernel",
        "--target",
        "x86_64-unknown-none",
    ]);
    if build_result != ExitCode::SUCCESS {
        return build_result;
    }

    verify_kernel_elf()
}

fn verify_kernel_elf() -> ExitCode {
    const ELF_PATH: &str = "target/x86_64-unknown-none/debug/kernel";

    let header = match Command::new("readelf").args(["-hW", ELF_PATH]).output() {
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

    let sections = match Command::new("readelf").args(["-SW", ELF_PATH]).output() {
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

    let program_headers = match Command::new("readelf").args(["-lW", ELF_PATH]).output() {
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
        "  cargo xtask verify       Run formatting, host tests and freestanding kernel ELF build"
    );
    println!("  cargo xtask test-host    Run workspace host tests");
    println!("  cargo xtask check-kernel Build the no_std kernel ELF for x86_64-unknown-none");
}

#[cfg(test)]
mod tests {
    use super::{TaskCommand, parse_command};

    #[test]
    fn parses_supported_commands() {
        assert_eq!(parse_command(Some("verify")), TaskCommand::Verify);
        assert_eq!(
            parse_command(Some("check-kernel")),
            TaskCommand::CheckKernel
        );
        assert_eq!(parse_command(Some("test-host")), TaskCommand::TestHost);
        assert_eq!(parse_command(Some("help")), TaskCommand::Help);
    }

    #[test]
    fn distinguishes_missing_and_unknown_commands() {
        assert_eq!(parse_command(None), TaskCommand::Missing);
        assert_eq!(parse_command(Some("not-a-command")), TaskCommand::Unknown);
    }
}
