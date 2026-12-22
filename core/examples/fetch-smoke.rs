use invoicespan_core::{Choice, fetch_rules, list_rules, load_profile, load_rules};
fn main() -> Result<(), &'static str> {
    let path =
        std::path::PathBuf::from(std::env::var_os("ISPAN_RULES_DIR").ok_or("cache required")?);
    if !path.is_absolute() {
        return Err("absolute cache required");
    }
    let dir = Some(path.as_path());
    let choice = Choice::today();
    let p = load_profile("peppol@3.0.22", &choice).map_err(|e| e.code)?;
    if p.engine_version != "0.4.0" || p.version != "3.0.22" {
        return Err("wrong version");
    }
    let status = list_rules(dir, &choice.today)
        .profiles
        .iter()
        .find(|r| r.id == p.id && r.version == p.version)
        .map(|r| r.status);
    match std::env::args().nth(1).as_deref() {
        Some("fetch") if status == Some("MISSING") => {
            let from = std::env::var_os("ISPAN_SMOKE_SOURCES").map(std::path::PathBuf::from);
            fetch_rules(&p, dir, from.as_deref()).map_err(|e| {
                if let Some(cause) = e.fetch_cause {
                    eprintln!("cause: {cause}");
                }
                e.code
            })?;
        }
        Some("load") if status == Some("READY") => {
            let rules = load_rules(&p, dir).map_err(|e| e.code)?;
            let report = invoicespan_core::check(
                &rules,
                &[invoicespan_core::Input::BufferedStdin(
                    include_bytes!("../tests/fixtures/example.xml").to_vec(),
                )],
                &invoicespan_core::CheckOptions::default(),
            );
            if report.exit_code() != 0
                || !report
                    .documents
                    .first()
                    .is_some_and(|d| d.checks.len() == 3)
            {
                return Err("unexpected schema or stylesheets");
            }
        }
        _ => return Err("invalid smoke stage or cache status"),
    }
    Ok(())
}
