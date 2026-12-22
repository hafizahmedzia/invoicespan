use crate::commands::{Output, check, rules};
use clap::{
    Parser, Subcommand,
    error::{ContextKind, ContextValue, ErrorKind},
};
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
            let text = match ours(&e) {
                Some(names) => format!("invalid arguments; check {names}; use ispan --help\n"),
                None => "invalid arguments; use ispan --help\n".into(),
            };
            Output::new(clap::Error::raw(e.kind(), text).to_string(), true, 2)
        }
    }
}
/// The flags or commands of ispan that the mistake is about, or that were probably meant.
/// Never what was typed: for an unknown argument that is all there is.
fn ours(e: &clap::Error) -> Option<String> {
    let kinds: &[ContextKind] = match e.kind() {
        ErrorKind::UnknownArgument => &[ContextKind::SuggestedArg],
        ErrorKind::InvalidSubcommand => &[ContextKind::SuggestedSubcommand],
        ErrorKind::InvalidValue
        | ErrorKind::NoEquals
        | ErrorKind::ValueValidation
        | ErrorKind::TooManyValues
        | ErrorKind::TooFewValues
        | ErrorKind::WrongNumberOfValues
        | ErrorKind::ArgumentConflict
        | ErrorKind::MissingRequiredArgument => &[ContextKind::InvalidArg, ContextKind::PriorArg],
        _ => &[],
    };
    let names: Vec<_> = kinds
        .iter()
        .filter_map(|kind| e.get(*kind))
        .flat_map(|value| match value {
            ContextValue::String(name) => vec![name.clone()],
            ContextValue::Strings(names) => names.clone(),
            _ => vec![],
        })
        .collect();
    (!names.is_empty()).then(|| names.join(", "))
}
