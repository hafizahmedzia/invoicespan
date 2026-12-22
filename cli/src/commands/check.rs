use super::*;
use invoicespan_core::{
    Disclosure, Input, Request, SupportReport, render_json, render_support, render_support_json,
    render_text, today,
};
use std::io::IsTerminal;
#[derive(clap::Args)]
pub struct Args {
    /// XML files, folders with XML files, or - for standard input.
    #[arg(required = true, value_name = "PATH")]
    paths: Vec<PathBuf>,
    /// The rules to check with: ID or ID@VERSION, for example peppol or xrechnung@3.0.2.
    #[arg(long)]
    profile: Option<String>,
    /// Also check with a later version of the profile, and show what changes.
    #[arg(long, value_name = "VERSION|next")]
    compare: Option<String>,
    /// With --compare: use the worse exit code of both versions.
    #[arg(long)]
    fail_on_next: bool,
    /// Text for people, JSON for programs.
    #[arg(long, value_enum, default_value = "text")]
    format: Format,
    /// Never color the text. NO_COLOR does the same. There is no color on Windows.
    #[arg(long)]
    no_color: bool,
    /// Show unmasked findings and file paths only on local terminals outside CI.
    #[arg(long)]
    show_values: bool,
    /// Print a report you can send to somebody who helps you: rules, fields and places, and
    /// nothing that is written in the invoice. Not together with --show-values.
    #[arg(long, conflicts_with = "show_values")]
    support_report: bool,
}
pub fn run(args: Args) -> Output {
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
    let disclosure = if !args.show_values {
        Disclosure::Masked
    } else if std::io::stdout().is_terminal()
        && std::io::stderr().is_terminal()
        && std::env::var_os("CI").is_none()
    {
        Disclosure::Allowed
    } else {
        Disclosure::Denied
    };
    let dir = cache();
    let request = Request {
        profile: args.profile.as_deref(),
        compare: args.compare.as_deref(),
        fail_on_next: args.fail_on_next,
        today: today(),
        rules_dir: dir.as_deref(),
        disclosure,
    };
    let report = invoicespan_core::run(&request, &inputs);
    if args.support_report {
        let support = SupportReport::new(&report);
        let text = match args.format {
            Format::Json => render_support_json(&support),
            Format::Text => render_support(&support),
        };
        return Output::new(text, false, report.exit_code());
    }
    // A Windows console shows color codes as text until a program switches it over, and that
    // takes unsafe code or another crate. The labels say the same without color.
    let color = !cfg!(windows)
        && !args.no_color
        && std::env::var_os("NO_COLOR").is_none()
        && std::io::stdout().is_terminal();
    match args.format {
        Format::Json => Output::new(render_json(&report), false, report.exit_code()),
        Format::Text => Output::new(
            render_text(&report, color),
            report.run_error.is_some(),
            report.exit_code(),
        ),
    }
}
