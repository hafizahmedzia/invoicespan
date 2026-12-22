use crate::commands::{Output, check, rules};
use clap::{Parser, Subcommand, error::ErrorKind};
#[derive(Parser)]
#[command(
    name = "ispan",
    version,
    about = "Check Peppol, XRechnung and EN 16931 invoices offline with verified rules."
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

pub(crate) fn dispatch(args: impl IntoIterator<Item = std::ffi::OsString>) -> Output {
    match Cli::try_parse_from(args) {
        Ok(cli) => match cli.command {
            Action::Check(args) => check::run(args),
            Action::Rules(args) => rules::run(args),
        },
        Err(e) if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) => {
            Output::new(e.to_string(), false, 0)
        }
        Err(e) => {
            // The original diagnostics may echo input paths.
            let safe = clap::Error::raw(e.kind(), "invalid arguments; use ispan --help\n");
            Output::new(safe.to_string(), true, 2)
        }
    }
}
