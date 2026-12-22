use super::*;
use invoicespan_core::{Choice, fetch_rules, list_rules, load_profile};
#[derive(clap::Subcommand)]
pub enum Action {
    Fetch {
        profile: String,
        #[arg(long)]
        from_dir: Option<PathBuf>,
    },
    List {
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
}
pub fn run(args: Action) -> Output {
    let dir = cache();
    let dir = dir.as_deref();
    let choice = Choice::today();
    match args {
        Action::Fetch { profile, from_dir } => {
            let p = match load_profile(&profile, &choice) {
                Ok(p) => p,
                Err(e) => return problem(e),
            };
            let already = list_rules(dir, &choice)
                .profiles
                .iter()
                .any(|r| r.id == p.id && r.version == p.version && r.status == "READY");
            let mut response = match fetch_rules(&p, dir, from_dir.as_deref()) {
                Ok(r) => Output::new(
                    format!(
                        "{} {} {}",
                        p.id,
                        r.release,
                        if already { "already ready" } else { "ready" }
                    ),
                    false,
                    0,
                ),
                Err(e) => {
                    let cause = e.fetch_cause;
                    let mut output = problem(e);
                    if let Some(cause) = cause {
                        output.stderr.push_str(&format!("cause: {cause}\n"));
                    }
                    output
                }
            };
            if !already {
                response
                    .stderr
                    .insert_str(0, "Fetching and verifying pinned rules...\n");
            }
            response
        }
        Action::List { format } => {
            let list = list_rules(dir, &choice);
            match format {
                Format::Json => Output::new(
                    list.json(),
                    false,
                    list.run_error.as_ref().map_or(0, |e| e.exit()),
                ),
                Format::Text => {
                    if let Some(e) = list.run_error {
                        problem(e)
                    } else {
                        Output::new(list.text(), false, 0)
                    }
                }
            }
        }
    }
}
