use super::*;
use invoicespan_core::{Input, render_json, render_text, run_check};
use std::io::IsTerminal;
#[derive(clap::Args)]
pub struct Args {
    #[arg(required = true, value_name = "PATH")]
    paths: Vec<PathBuf>,
    #[arg(long)]
    profile: Option<String>,
    #[arg(long, value_enum, default_value = "text")]
    format: Format,
    #[arg(long)]
    no_color: bool,
}
pub fn run(args: Args) -> u8 {
    let inputs: Vec<_> = args
        .paths
        .into_iter()
        .map(|p| {
            if p.as_os_str() == "-" {
                Input::Stdin
            } else {
                Input::Path(p)
            }
        })
        .collect();
    let report = run_check(args.profile.as_deref(), &inputs, cache().as_deref());
    let color =
        !args.no_color && std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal();
    match args.format {
        Format::Json => output(&render_json(&report), false, report.exit_code()),
        Format::Text => output(
            &render_text(&report, color),
            report.run_error.is_some(),
            report.exit_code(),
        ),
    }
}
