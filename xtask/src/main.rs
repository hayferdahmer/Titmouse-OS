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
    run_cargo(&[
        "build",
        "--locked",
        "-p",
        "kernel",
        "--bin",
        "kernel",
        "--target",
        "x86_64-unknown-none",
    ])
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
