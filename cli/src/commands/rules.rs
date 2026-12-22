use super::*;
use invoicespan_core::{
    Problem, fetch_rules, list_rules, resolve_profile, today, update_rules, use_rules,
};
use std::io::{IsTerminal, Write};
#[derive(clap::Subcommand)]
pub enum Action {
    /// Download and verify the rules of one profile version.
    Fetch {
        /// ID or ID@VERSION, for example peppol or peppol@3.1.0.
        #[arg(value_name = "PROFILE")]
        profile: String,
        /// Take the official files from this folder where it has them.
        #[arg(long)]
        from_dir: Option<PathBuf>,
    },
    /// Fetch every rules version this ispan knows. It does not look for newer ones:
    /// a new version comes with a new ispan.
    Update {
        /// Only the versions of this profile, for example peppol.
        #[arg(value_name = "ID")]
        profile: Option<String>,
    },
    /// Choose the version that a profile without a version means.
    Use {
        /// ID@VERSION records the choice; ID alone goes back to the version mandatory today.
        #[arg(value_name = "PROFILE")]
        profile: String,
    },
    /// Show the known versions, their state and their hashes.
    List {
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
}
fn failed(e: Problem) -> Output {
    let cause = e.fetch_cause;
    let mut output = problem(e);
    if let Some(cause) = cause {
        output.stderr.push_str(&format!("cause: {cause}\n"));
    }
    output
}
const PROGRESS: &str = "Fetching and verifying pinned rules...\n";
/// A download can take minutes, so a person sees the line before it starts. Anywhere else it
/// comes with the rest of the output, which is then whole or absent.
fn progress(name: &str) -> &'static str {
    let mut screen = std::io::stderr();
    if !screen.is_terminal() {
        return PROGRESS;
    }
    let _ = writeln!(screen, "Fetching and verifying the rules of {name}...");
    ""
}
fn fetch(profile: &str, dir: Option<&Path>, from: Option<&Path>) -> Output {
    let p = match resolve_profile(profile, &today(), dir) {
        Ok((p, _)) => p,
        Err(e) => return problem(e),
    };
    let already = ready(&p, dir);
    let shown = if already { "" } else { progress(&p.spec()) };
    let mut response = match fetch_rules(&p, dir, from) {
        Ok(r) => Output::new(state(&p.id, &r.release, already), false, 0),
        Err(e) => failed(e),
    };
    response.stderr.insert_str(0, shown);
    response
}
fn state(id: &str, version: &str, already: bool) -> String {
    let text = if already { "already ready" } else { "ready" };
    format!("{id} {version} {text}\n")
}
fn ready(p: &invoicespan_core::Profile, dir: Option<&Path>) -> bool {
    list_rules(dir, &today())
        .profiles
        .iter()
        .any(|r| r.id == p.id && r.version == p.version && r.status == "READY")
}
fn update(profile: Option<&str>, dir: Option<&Path>) -> Output {
    let mut shown = "";
    let updates = match update_rules(profile, dir, |p| shown = progress(&p.spec())) {
        Ok(updates) => updates,
        Err(e) => return problem(e),
    };
    let mut output = Output {
        stdout: String::new(),
        stderr: shown.into(),
        exit: 0,
    };
    for u in updates {
        let (id, version) = (&u.profile.id, &u.profile.version);
        match u.result {
            Ok(_) => output.stdout.push_str(&state(id, version, u.already)),
            Err(e) => {
                output.stdout.push_str(&format!("{id} {version} failed\n"));
                output.exit = output.exit.max(e.exit());
                output.stderr.push_str(&format!("{id} {version}: "));
                output.stderr.push_str(&failed(e).stderr);
            }
        }
    }
    output
}
fn choose(profile: &str, dir: Option<&Path>) -> Output {
    let used = match use_rules(profile, &today(), dir) {
        Ok(used) => used,
        Err(e) => return problem(e),
    };
    let p = &used.profile;
    let mut text = if profile.contains('@') {
        format!("{} now means {}\n", p.id, p.spec())
    } else {
        format!("{} uses its default again: {} today\n", p.id, p.spec())
    };
    if !ready(p, dir) {
        text.push_str(&format!(
            "not fetched yet; run: ispan rules fetch {}\n",
            p.spec()
        ));
    }
    let mut output = Output::new(text, false, 0);
    if used.repaired {
        output
            .stderr
            .push_str("note: the file with earlier choices was damaged and has been replaced\n");
    }
    output
}
pub fn run(args: Action) -> Output {
    let dir = cache();
    let dir = dir.as_deref();
    match args {
        Action::Fetch { profile, from_dir } => fetch(&profile, dir, from_dir.as_deref()),
        Action::Update { profile } => update(profile.as_deref(), dir),
        Action::Use { profile } => choose(&profile, dir),
        Action::List { format } => {
            let list = list_rules(dir, &today());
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
