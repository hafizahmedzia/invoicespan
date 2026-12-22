use crate::{compare::differences, location, *};
use std::fmt::Write;
fn paint(label: &str, color: bool) -> String {
    if !color {
        return label.into();
    }
    let code = match label {
        "PASS" => 32,
        "WARNING" | "WARN" => 33,
        "FAIL" | "FATAL" => 31,
        _ => 35,
    };
    format!("\x1b[{code}m{label}\x1b[0m")
}
pub(super) fn verdict(v: Verdict) -> &'static str {
    match v {
        Verdict::Pass => "PASS",
        Verdict::Fail => "FAIL",
        Verdict::InputError => "INPUT_ERROR",
        Verdict::Incomplete => "INCOMPLETE",
        Verdict::Unsupported => "UNSUPPORTED",
    }
}
/// What follows a verdict: the problem, or the number of findings.
fn detail(checks: &[CheckRun], findings: &[Finding], error: Option<&Problem>) -> String {
    match error {
        Some(e) if e.code == "INCOMPLETE" => {
            let missing: Vec<_> = checks
                .iter()
                .filter_map(|c| match c.status {
                    CheckStatus::Ran => None,
                    CheckStatus::Failed => Some(format!("{} (failed)", c.name)),
                    CheckStatus::NotRun => Some(c.name.clone()),
                })
                .collect();
            format!("  not run: {}", missing.join(", "))
        }
        Some(e) => format!("  {} ({})", e.message, e.code),
        None if findings.is_empty() => String::new(),
        None => {
            let count = |sev| findings.iter().filter(|f| f.severity == sev).count();
            let info = match count("INFO") {
                0 => String::new(),
                n => format!(", {n} info"),
            };
            format!(
                "  ({} fatal, {} warnings{info})",
                count("FATAL"),
                count("WARNING")
            )
        }
    }
}
/// `label` is the severity, or the change and the severities of a comparison.
fn finding(out: &mut String, label: &str, f: &Finding) {
    let id = f.rule_id.as_deref().unwrap_or(if f.source == "SCHEMA" {
        "schema"
    } else {
        "(no rule id)"
    });
    let _ = write!(out, "  {label}  {id}");
    if !f.bt.is_empty() {
        let _ = write!(out, "  {}", f.bt.join(","));
    }
    if let (Some(l), Some(c)) = (f.line, f.column) {
        let _ = write!(out, "  line {l}:{c}");
    }
    if let Some(loc) = &f.location {
        // JSON has the engine's own path, which names a namespace in every step.
        let _ = write!(out, "  {}", location::short(loc).unwrap_or(loc.clone()));
    }
    let _ = match &f.explanation {
        Some(e) => writeln!(
            out,
            "\n         {}\n         Why: {}\n         Fix: {}",
            e.title, e.why, e.fix
        ),
        None => writeln!(out, "\n         {} (no explanation yet)", f.message),
    };
}
fn severity(name: &str, color: bool) -> String {
    paint(if name == "WARNING" { "WARN" } else { name }, color)
}
/// The differences first, then what the version in use reports in any case.
fn compared(out: &mut String, d: &DocumentReport, next: &DocumentCompare, color: bool) {
    let mut shown = vec![false; d.findings.len()];
    if next.changes.is_none() {
        out.push_str("  not compared: a check did not finish\n");
    } else {
        for (change, i, j) in differences(&d.findings, &next.findings) {
            if let Some(i) = i {
                shown[i] = true;
            }
            let (old, new) = (i.map(|i| &d.findings[i]), j.map(|j| &next.findings[j]));
            let label = match (old, new) {
                (Some(old), Some(new)) => format!(
                    "{} -> {}",
                    severity(old.severity, color),
                    severity(new.severity, color)
                ),
                (one, other) => one
                    .or(other)
                    .map_or_else(String::new, |f| severity(f.severity, color)),
            };
            if let Some(f) = new.or(old) {
                finding(out, &format!("{change}  {label}"), f);
            }
        }
    }
    findings(out, &d.findings, &shown, color);
}
/// `skip` is empty, or says for each finding whether it has been shown.
fn findings(out: &mut String, all: &[Finding], skip: &[bool], color: bool) {
    for sev in ["FATAL", "WARNING", "INFO"] {
        for (i, f) in all.iter().enumerate() {
            if f.severity == sev && !skip.get(i).is_some_and(|s| *s) {
                finding(out, &severity(sev, color), f);
            }
        }
    }
}
fn counts(s: &Summary) -> String {
    format!(
        "{} pass, {} fail, {} incomplete, {} unsupported, {} input errors",
        s.pass, s.fail, s.incomplete, s.unsupported, s.input_error
    )
}
pub fn render_text(report: &RunReport, color: bool) -> String {
    let mut out = String::new();
    if let Some(e) = &report.run_error {
        let code = if e.code == "SHOW_VALUES_NOT_ALLOWED" {
            " (SHOW_VALUES_NOT_ALLOWED)"
        } else {
            ""
        };
        return format!("error: {}{code}\nhint: {}\n", e.summary(), e.hint());
    }
    let version = report.profile.version.as_deref().unwrap_or_default();
    // "now" would be wrong once the later version is mandatory.
    let outdated = report.notices.iter().any(|n| n.code == "RULES_OUTDATED");
    let now = if outdated { "" } else { " now" };
    let from = |c: &CompareInfo| match &c.mandatory_from {
        Some(date) => format!("from {date}"),
        None => format!("with {}", c.version),
    };
    for d in &report.documents {
        let path = match d.path.as_deref() {
            Some("<stdin>") if d.kind == "STDIN" => " <stdin>".to_string(),
            Some(path) if !report.masked => format!(" {}", path.escape_debug()),
            _ => String::new(),
        };
        let _ = write!(
            out,
            "#{}{path}  {}",
            d.input,
            paint(verdict(d.verdict), color)
        );
        let details = detail(&d.checks, &d.findings, d.error.as_ref());
        match (&d.compare, &report.compare) {
            (Some(next), Some(info)) => {
                let _ = writeln!(
                    out,
                    "{now} ({version}){details}  ·  {} {} ({}){}",
                    paint(verdict(next.verdict), color),
                    from(info),
                    info.version,
                    detail(&next.checks, &next.findings, next.error.as_ref())
                );
                compared(&mut out, d, next, color);
            }
            _ => {
                let _ = writeln!(out, "{details}");
                findings(&mut out, &d.findings, &[], color);
            }
        }
    }
    for n in &report.notices {
        let _ = writeln!(out, "note: {} ({})", n.message, n.code);
    }
    let s = &report.summary;
    let explained = |s: &Summary| {
        format!(
            "{} of {} findings explained",
            s.explained_findings, s.findings
        )
    };
    let _ = match &report.compare {
        None => writeln!(
            out,
            "{} entries: {}. {}.",
            s.entries,
            counts(s),
            explained(s)
        ),
        Some(next) => writeln!(
            out,
            "{} entries{now}: {}, {} · {}: {}, {}",
            s.entries,
            counts(s),
            explained(s),
            from(next),
            counts(&next.summary),
            explained(&next.summary)
        ),
    };
    let p = &report.profile;
    let digest = |rules: &Option<RulesInfo>| {
        rules
            .as_ref()
            .and_then(|r| r.sources.first())
            .and_then(|s| s.digest.get(..12))
            .unwrap_or("unknown")
            .to_owned()
    };
    let configuration = p
        .rules
        .as_ref()
        .and_then(RulesInfo::configuration)
        .map_or_else(String::new, |date| format!(" · configuration {date}"));
    let (with, other) = report
        .compare
        .as_ref()
        .map_or_else(Default::default, |next| {
            (
                format!(" compared with {}", next.version),
                format!(" and {}", digest(&next.rules)),
            )
        });
    let _ = writeln!(
        out,
        "Profile {} {version}{with}{configuration} · rules archive sha256 {}{other} · {} {} · {}",
        p.id.as_deref().unwrap_or_default(),
        digest(&p.rules),
        report.engine.name,
        report.engine.version,
        if report.masked {
            "values and file names masked"
        } else {
            "values shown"
        }
    );
    let _ = match &report.compare {
        None => writeln!(out, "Exit code {}", s.exit_code),
        Some(next) if next.fail_on_next => writeln!(
            out,
            "Exit code {} (the worse of {version} and {})",
            s.exit_code, next.version
        ),
        Some(next) => writeln!(
            out,
            "Exit code {} (from {version}; use --fail-on-next to fail on {})",
            s.exit_code, next.version
        ),
    };
    out
}
impl RulesList {
    pub fn text(&self) -> String {
        let mut out = String::new();
        for r in &self.profiles {
            let _ = write!(
                out,
                "{} {} {}{} {}",
                r.id,
                r.version,
                r.status.to_lowercase(),
                if r.selected { ", selected" } else { "" },
                self.cache_dir.as_deref().unwrap_or_default()
            );
            if let Some(info) = &r.rules {
                for source in &info.sources {
                    let _ = write!(
                        out,
                        " {} {} {}",
                        source.file, source.algorithm, source.digest
                    );
                }
                for sheet in &info.stylesheets {
                    let _ = write!(out, " {} {} {}", sheet.name, sheet.version, sheet.sha256);
                }
            }
            if let Some(msg) = &r.reason {
                let _ = write!(out, " {msg}");
            }
            out.push('\n');
        }
        out
    }
}
