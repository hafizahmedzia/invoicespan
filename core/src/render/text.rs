use crate::*;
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
    for d in &report.documents {
        let verdict = match d.verdict {
            Verdict::Pass => "PASS",
            Verdict::Fail => "FAIL",
            Verdict::InputError => "INPUT_ERROR",
            Verdict::Incomplete => "INCOMPLETE",
            Verdict::Unsupported => "UNSUPPORTED",
        };
        let _ = write!(
            out,
            "#{}{}  {}",
            d.input,
            match d.path.as_deref() {
                Some("<stdin>") if d.kind == "STDIN" => " <stdin>".to_string(),
                Some(path) if !report.masked => format!(" {}", path.escape_debug()),
                _ => String::new(),
            },
            paint(verdict, color)
        );
        if let Some(e) = &d.error {
            if e.code == "INCOMPLETE" {
                let missing = d
                    .checks
                    .iter()
                    .filter(|c| c.status != CheckStatus::Ran)
                    .map(|c| {
                        format!(
                            "{}{}",
                            c.name,
                            if c.status == CheckStatus::Failed {
                                " (failed)"
                            } else {
                                ""
                            }
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                let _ = write!(out, "  not run: {missing}");
            } else {
                let _ = write!(out, "  {} ({})", e.message, e.code);
            }
        } else if !d.findings.is_empty() {
            let count = |sev| d.findings.iter().filter(|f| f.severity == sev).count();
            let _ = write!(
                out,
                "  ({} fatal, {} warnings",
                count("FATAL"),
                count("WARNING")
            );
            match count("INFO") {
                0 => out.push(')'),
                n => {
                    let _ = write!(out, ", {n} info)");
                }
            }
        }
        out.push('\n');
        for sev in ["FATAL", "WARNING", "INFO"] {
            for f in d.findings.iter().filter(|f| f.severity == sev) {
                let id = f.rule_id.as_deref().unwrap_or(if f.source == "SCHEMA" {
                    "schema"
                } else {
                    "(no rule id)"
                });
                let label = if sev == "WARNING" { "WARN" } else { sev };
                let _ = write!(out, "  {}  {id}", paint(label, color));
                if !f.bt.is_empty() {
                    let _ = write!(out, "  {}", f.bt.join(","));
                }
                if let (Some(l), Some(c)) = (f.line, f.column) {
                    let _ = write!(out, "  line {l}:{c}");
                }
                if let Some(loc) = &f.location {
                    let _ = write!(out, "  {loc}");
                }
                if let Some(e) = &f.explanation {
                    let _ = writeln!(
                        out,
                        "\n         {}\n         Why: {}\n         Fix: {}",
                        e.title, e.why, e.fix
                    );
                } else {
                    let _ = writeln!(out, "\n         {} (no explanation yet)", f.message);
                }
            }
        }
    }
    for n in &report.notices {
        let _ = writeln!(out, "note: {} ({})", n.message, n.code);
    }
    let s = &report.summary;
    let _ = writeln!(
        out,
        "{} entries: {} pass, {} fail, {} incomplete, {} unsupported, {} input errors. {} of {} findings explained.",
        s.entries,
        s.pass,
        s.fail,
        s.incomplete,
        s.unsupported,
        s.input_error,
        s.explained_findings,
        s.findings
    );
    let p = &report.profile;
    let digest = p
        .rules
        .as_ref()
        .and_then(|r| r.sources.first())
        .and_then(|s| s.digest.get(..12))
        .unwrap_or("unknown");
    let configuration = p
        .rules
        .as_ref()
        .and_then(RulesInfo::configuration)
        .map_or_else(String::new, |date| format!(" · configuration {date}"));
    let _ = writeln!(
        out,
        "Profile {} {}{configuration} · rules archive sha256 {digest} · {} {} · {}",
        p.id.as_deref().unwrap_or_default(),
        p.version.as_deref().unwrap_or_default(),
        report.engine.name,
        report.engine.version,
        if report.masked {
            "values and file names masked"
        } else {
            "values shown"
        }
    );
    let _ = writeln!(out, "Exit code {}", s.exit_code);
    out
}
impl RulesList {
    pub fn text(&self) -> String {
        let mut out = String::new();
        for r in &self.profiles {
            let _ = write!(
                out,
                "{} {} {} {}",
                r.id,
                r.version,
                r.status.to_lowercase(),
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
