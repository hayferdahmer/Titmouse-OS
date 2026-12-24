use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let command = std::env::args().nth(1);

    match command.as_deref() {
        Some("verify") => verify(),
        Some("check-kernel") => run_cargo(&[
            "check",
            "--locked",
            "-p",
            "kernel",
            "--target",
            "x86_64-unknown-none",
        ]),
        Some("test-host") => run_cargo(&["test", "--locked", "--workspace"]),
        Some("help") | None => {
            print_help();
            if command.is_none() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Some(other) => {
            eprintln!("Unknown xtask command: {other}");
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn verify() -> ExitCode {
    let checks: [&[&str]; 3] = [
        &["fmt", "--all", "--", "--check"],
        &["test", "--locked", "--workspace"],
        &[
            "check",
            "--locked",
            "-p",
            "kernel",
            "--target",
            "x86_64-unknown-none",
        ],
    ];

    for args in checks {
        let result = run_cargo(args);
        if result != ExitCode::SUCCESS {
            return result;
        }
    }

    println!("M0_VERIFY_OK");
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
    println!("  cargo xtask verify       Run formatting, host tests and kernel target check");
    println!("  cargo xtask test-host    Run workspace host tests");
    println!("  cargo xtask check-kernel Check the no_std kernel crate for x86_64-unknown-none");
}
