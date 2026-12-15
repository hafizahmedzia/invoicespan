mod commands;
use clap::{Parser, Subcommand, error::ErrorKind};
use commands::{check, rules};
use std::process::ExitCode;
#[derive(Parser)]
#[command(
    name = "ispan",
    version,
    about = "Check Peppol UBL invoices offline with verified rules."
)]
struct Cli {
    #[command(subcommand)]
    command: Action,
}
#[derive(Subcommand)]
enum Action {
    Check(check::Args),
    #[command(subcommand)]
    Rules(rules::Action),
}
fn main() -> ExitCode {
    let code = match Cli::try_parse() {
        Ok(cli) => match cli.command {
            Action::Check(args) => check::run(args),
            Action::Rules(args) => rules::run(args),
        },
        Err(e) if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) => {
            if e.print().is_ok() { 0 } else { 3 }
        }
        Err(e) => {
            // Raw clap diagnostics can repeat a path supplied as a bad argument.
            let _ = clap::Error::raw(e.kind(), "invalid arguments; use ispan --help\n").print();
            2
        }
    };
    ExitCode::from(code)
}
