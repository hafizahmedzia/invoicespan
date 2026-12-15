use clap::{Parser, error::ErrorKind};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "ispan",
    version,
    about = "InvoiceSpan workspace preview. Validation is not yet available."
)]
struct Cli {}

fn main() -> ExitCode {
    match Cli::try_parse() {
        Err(e) if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) => {
            if e.print().is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(3)
            }
        }
        _ => {
            // Fail closed until the check command exists. Never echo input paths.
            eprintln!("ispan: validation is not available in this build");
            ExitCode::from(2)
        }
    }
}
