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
