//! The support report as text: short enough to read before it is sent.
use super::text::verdict;
use crate::*;
use std::fmt::Write;

pub fn render_support(report: &SupportReport<'_>) -> String {
    let mut out = String::from(
        "InvoiceSpan support report\n\
         It names rules, fields and places. It has no value from the invoice and no file name.\n\
         Read it before you send it.\n\n",
    );
    let (tool, engine, on) = (report.tool, report.engine, &report.platform);
    let _ = writeln!(
        out,
        "Program   {} {} on {} {}, {} {}",
        tool.name, tool.version, on.os, on.arch, engine.name, engine.version
    );
    let p = &report.profile;
    if let (Some(id), Some(version)) = (p.id, p.version) {
        rules(&mut out, &format!("{id} {version}"), p.rules);
        if let Some(next) = &report.compare {
            rules(&mut out, &format!("{id} {}", next.version), next.rules);
        }
    }
    if let Some(command) = report.command() {
        let _ = writeln!(out, "Repeat    {command}");
    }
    out.push('\n');
    if let Some(e) = report.run_error {
        let _ = writeln!(
            out,
            "Stopped before the first document: {} ({})",
            e.message, e.code
        );
    }
    for d in &report.documents {
        let _ = write!(out, "#{} {}", d.input, d.document_type.unwrap_or(d.kind));
        if let Some(scenario) = d.scenario {
            let _ = write!(out, "  {scenario}");
        }
        out.push('\n');
        result(&mut out, p.version, &d.result);
        if let (Some(side), Some(next)) = (&d.compare, &report.compare) {
            result(&mut out, Some(next.version), side);
        }
    }
    for n in report.notices {
        let _ = writeln!(out, "note: {} ({})", n.message, n.code);
    }
    let _ = writeln!(out, "Exit code {}", report.summary.exit_code);
    out
}
fn rules(out: &mut String, name: &str, info: Option<&RulesInfo>) {
    let Some(info) = info else {
        let _ = writeln!(out, "Rules     {name}, not loaded");
        return;
    };
    let _ = writeln!(out, "Rules     {name}");
    for s in &info.sources {
        let _ = writeln!(out, "          {} {} {}", s.file, s.algorithm, s.digest);
    }
    for s in &info.stylesheets {
        let _ = writeln!(
            out,
            "          {} {} sha256 {}",
            s.name, s.version, s.sha256
        );
    }
}
fn result(out: &mut String, version: Option<&str>, r: &SupportResult<'_>) {
    let _ = write!(
        out,
        "  {}: {}",
        version.unwrap_or_default(),
        verdict(r.verdict)
    );
    if let Some(e) = r.error {
        let _ = write!(out, ", {} ({})", e.message, e.code);
    }
    out.push('\n');
    for c in r.checks {
        let status = match c.status {
            CheckStatus::Ran => "ran",
            CheckStatus::Failed => "failed",
            CheckStatus::NotRun => "not run",
        };
        let _ = writeln!(out, "    {} {status}", c.name);
    }
    for f in &r.findings {
        let _ = write!(out, "    {}  {}", f.severity, f.rule_id.unwrap_or(f.source));
        if !f.bt.is_empty() {
            let _ = write!(out, "  {}", f.bt.join(","));
        }
        if let (Some(line), Some(column)) = (f.line, f.column) {
            let _ = write!(out, "  line {line}:{column}");
        }
        if let Some(location) = &f.location {
            let _ = write!(out, "  {location}");
        }
        if let Some(title) = f.title {
            let _ = write!(out, "\n      {title}");
        }
        out.push('\n');
    }
}
