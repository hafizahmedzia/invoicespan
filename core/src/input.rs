use crate::{engine::EngineError, mask::Mask, *};
use roxmltree::Document;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};
const MAX: u64 = 20 * 1024 * 1024;
pub enum Input {
    Path(PathBuf),
    Stdin,
    /// A stdin stream already in memory, subject to the same input limits.
    BufferedStdin(Vec<u8>),
}
#[derive(Default)]
pub struct CheckOptions<'a> {
    /// Only the CLI determines terminal eligibility. Library callers must explicitly opt in.
    pub show_values: bool,
    /// Another version of the same profile to compare with.
    pub compare: Option<&'a Rules>,
    /// The exit code is then the worse of both versions.
    pub fail_on_next: bool,
}
enum Entry<'a> {
    Buffered(&'a [u8]),
    File(PathBuf),
    Stdin,
    FolderError(Option<PathBuf>, Problem),
}
fn unreadable() -> Problem {
    Problem::new("READ_FAILED", "could not read input")
}
fn empty() -> Problem {
    Problem::new("EMPTY_INPUT", "no XML files in folder")
}
fn xml_error() -> Problem {
    Problem::new("NOT_XML", "invalid XML")
}
fn depth_error() -> Problem {
    Problem::new("TOO_DEEP", "XML depth exceeds 256")
}
fn encoding_error() -> Problem {
    Problem::new("UNSUPPORTED_ENCODING", "use UTF-8 XML")
}

fn folder(path: &Path) -> Result<Vec<Entry<'static>>, Problem> {
    let mut files = vec![];
    for item in fs::read_dir(path).map_err(|_| unreadable())? {
        let item = item.map_err(|_| unreadable())?;
        let path = item.path();
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("xml"))
            && item.file_type().map_err(|_| unreadable())?.is_file()
        {
            files.push(path)
        }
    }
    if files.is_empty() {
        return Err(empty());
    }
    files.sort_by(|a, b| {
        a.as_os_str()
            .as_encoded_bytes()
            .cmp(b.as_os_str().as_encoded_bytes())
    });
    Ok(files.into_iter().map(Entry::File).collect())
}
fn expand(inputs: &[Input]) -> Vec<Entry<'_>> {
    let mut entries = vec![];
    for input in inputs {
        match input {
            Input::BufferedStdin(bytes) => entries.push(Entry::Buffered(bytes)),
            Input::Stdin => entries.push(Entry::Stdin),
            Input::Path(p) if p.is_dir() => match folder(p) {
                Ok(v) => entries.extend(v),
                Err(e) => entries.push(Entry::FolderError(Some(p.clone()), e)),
            },
            Input::Path(p) => entries.push(Entry::File(p.clone())),
        }
    }
    if entries.is_empty() {
        entries.push(Entry::FolderError(None, empty()))
    }
    entries
}
/// Opening a named pipe waits until somebody writes to it, so only regular files are opened.
/// A link counts as what it leads to.
fn open(path: &Path) -> Result<fs::File, Problem> {
    if !fs::metadata(path).map_err(|_| unreadable())?.is_file() {
        return Err(Problem::new(
            "READ_FAILED",
            "input is not a regular file; use - to read standard input",
        ));
    }
    fs::File::open(path).map_err(|_| unreadable())
}
fn read(reader: impl Read) -> Result<Vec<u8>, Problem> {
    let mut bytes = Vec::new();
    reader
        .take(MAX + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| unreadable())?;
    if bytes.len() as u64 > MAX {
        return Err(Problem::new("TOO_LARGE", "input exceeds 20 MiB"));
    }
    Ok(bytes)
}
fn parse(bytes: &[u8]) -> Result<Document<'_>, Problem> {
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes);
    if bytes.starts_with(b"<\0") || bytes.starts_with(b"\0<") || bytes.starts_with(b"\0\0\0<") {
        return Err(encoding_error());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| encoding_error())?;
    if let Some(header) = text
        .strip_prefix("<?xml")
        .filter(|s| s.starts_with(char::is_whitespace))
        .and_then(|s| s.split_once("?>"))
        .map(|x| x.0)
        && let Some((_, suffix)) = header.split_once("encoding")
        && let Some(s) = suffix.trim_start().strip_prefix('=').map(str::trim_start)
        && let Some(q @ ('\'' | '"')) = s.chars().next()
        && let Some((encoding, _)) = s[1..].split_once(q)
        && !encoding.eq_ignore_ascii_case("utf-8")
    {
        return Err(encoding_error());
    }
    // The parser knows a declaration from the same text in a comment, and stops there: it
    // never reads a DTD or an entity.
    let doc = Document::parse(text).map_err(|e| match e {
        roxmltree::Error::DtdDetected => {
            Problem::new("DOCTYPE_NOT_ALLOWED", "DOCTYPE is not allowed")
        }
        e => {
            let pos = e.pos();
            Problem::new("NOT_XML", format!("invalid XML at {}:{}", pos.row, pos.col))
        }
    })?;
    for node in doc.descendants().filter(|n| n.is_element()) {
        if node.ancestors().take(258).count() > 257 {
            return Err(depth_error());
        }
    }
    Ok(doc)
}
fn classify(root: roxmltree::ExpandedName<'_, '_>) -> &'static str {
    match (root.name(), root.namespace().unwrap_or_default()) {
        ("Invoice", "urn:oasis:names:specification:ubl:schema:xsd:Invoice-2") => "UBL_INVOICE",
        ("CreditNote", "urn:oasis:names:specification:ubl:schema:xsd:CreditNote-2") => {
            "UBL_CREDIT_NOTE"
        }
        (
            "CrossIndustryInvoice",
            "urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100",
        ) => "CII",
        _ => "UNKNOWN",
    }
}
fn process(
    rules: &Rules,
    i: usize,
    kind: &'static str,
    data: Result<Vec<u8>, Problem>,
    opts: &CheckOptions<'_>,
) -> DocumentReport {
    let mut d = DocumentReport::new(i, kind);
    let bytes = match data {
        Ok(b) => b,
        Err(e) => return d.stop(Verdict::InputError, e),
    };
    let doc = match parse(&bytes) {
        Ok(x) => x,
        Err(e) => return d.stop(Verdict::InputError, e),
    };
    let ty = classify(doc.root_element().tag_name());
    d.document_type = Some(ty);
    let unsupported = |p: &Profile| {
        let label = match ty {
            "UBL_INVOICE" => "UBL Invoice",
            "UBL_CREDIT_NOTE" => "UBL Credit Note",
            "CII" => "CII",
            _ => "document type",
        };
        let text = format!("{label} is not supported for {} {}", p.id, p.version);
        Problem::new("NOT_SUPPORTED", text)
    };
    let Some(set) = rules.profile.rules_for(ty) else {
        return d.stop(Verdict::Unsupported, unsupported(&rules.profile));
    };
    let mask = (!opts.show_values).then(|| Mask::collect(&doc));
    drop(doc);
    let base = evaluate(rules, set, &bytes, mask.as_ref());
    (d.scenario, d.verdict) = (base.scenario, base.verdict);
    (d.checks, d.findings, d.error) = (base.checks, base.findings, base.error);
    if let Some(next) = opts.compare {
        let next = match next.profile.rules_for(ty) {
            Some(set) => evaluate(next, set, &bytes, mask.as_ref()),
            None => Outcome::stopped(Verdict::Unsupported, unsupported(&next.profile)),
        };
        let mut side = DocumentCompare {
            verdict: next.verdict,
            checks: next.checks,
            findings: next.findings,
            error: next.error,
            changes: None,
        };
        side.changes = crate::compare::changes(&d, &side);
        d.compare = Some(side);
    }
    d
}

/// What one rule set says about a document that D1-D5 accepted.
struct Outcome {
    scenario: Option<String>,
    verdict: Verdict,
    checks: Vec<CheckRun>,
    findings: Vec<Finding>,
    error: Option<Problem>,
}
impl Outcome {
    fn stopped(verdict: Verdict, error: Problem) -> Self {
        Self {
            scenario: None,
            verdict,
            checks: vec![],
            findings: vec![],
            error: Some(error),
        }
    }
}
/// `set`: which of the rule sets of the profile is for this type of document.
fn evaluate(rules: &Rules, set: usize, bytes: &[u8], mask: Option<&Mask>) -> Outcome {
    let (engine, set) = (&rules.engines[set], &rules.profile.rule_set[set]);
    let out = match engine.validate(bytes) {
        Ok(x) => x,
        Err(EngineError::NotXml) => return Outcome::stopped(Verdict::InputError, xml_error()),
        Err(EngineError::TooDeep) => return Outcome::stopped(Verdict::InputError, depth_error()),
        Err(EngineError::WrongProfile) => {
            return Outcome::stopped(
                Verdict::Fail,
                Problem::new("PROFILE_MISMATCH", rules.profile.mismatch_text(&set.schema)),
            );
        }
        Err(EngineError::Failed) => {
            return Outcome::stopped(
                Verdict::Incomplete,
                Problem::new("ENGINE_FAILED", "engine failed"),
            );
        }
    };
    let mut findings = out.findings;
    if let Some(mask) = mask {
        for f in &mut findings {
            if f.source == "SCHEMA" {
                // The message is ours, and names the element at its end.
                if let Some(name) = f.location.take() {
                    let shown = crate::location::known(&name);
                    if let Some(text) = f.message.strip_suffix(&name) {
                        f.message = format!("{text}{shown}");
                    }
                    f.location = Some(shown.to_owned());
                }
            }
            f.message = mask.apply(std::mem::take(&mut f.message));
            f.location = f
                .location
                .take()
                .filter(|s| !s.is_empty())
                .map(|s| crate::location::masked(mask.apply(s)));
        }
    }
    crate::explain::attach(&mut findings, &rules.profile, set);
    let finished = out.checks.len() == 1 + set.stylesheets.len()
        && out.checks.iter().all(|c| c.status == CheckStatus::Ran);
    let rejected = findings
        .iter()
        .any(|f| f.severity == "FATAL" || f.source == "SCHEMA");
    Outcome {
        scenario: out.scenario,
        verdict: match (finished, rejected) {
            (false, _) => Verdict::Incomplete,
            (true, true) => Verdict::Fail,
            (true, false) => Verdict::Pass,
        },
        checks: out.checks,
        findings,
        error: (!finished).then(|| Problem::new("INCOMPLETE", "validation did not finish")),
    }
}
pub fn check(rules: &Rules, inputs: &[Input], opts: &CheckOptions<'_>) -> RunReport {
    let documents = expand(inputs)
        .into_iter()
        .enumerate()
        .map(|(i, entry)| {
            let path = match &entry {
                Entry::File(path) | Entry::FolderError(Some(path), _) if opts.show_values => {
                    Some(path.to_string_lossy().into_owned())
                }
                _ => None,
            };
            let (kind, data) = match entry {
                Entry::Buffered(bytes) => ("STDIN", read(bytes)),
                Entry::Stdin => ("STDIN", read(std::io::stdin().lock())),
                Entry::File(p) => ("FILE", open(&p).and_then(read)),
                Entry::FolderError(_, e) => ("FOLDER", Err(e)),
            };
            let mut doc = process(rules, i + 1, kind, data, opts);
            if path.is_some() {
                doc.path = path
            }
            doc
        })
        .collect();
    let mut report = RunReport::complete(
        ProfileInfo::loaded(&rules.profile, Some(rules.info.clone())),
        crate::engine::info(),
        documents,
    );
    report.masked = !opts.show_values;
    if let Some(next) = opts.compare {
        report.compared(CompareInfo::new(
            &next.profile,
            opts.fail_on_next,
            Some(next),
        ));
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{EngineOutput, ValidationEngine};

    /// An engine that reports one rule, or stops before its last stylesheet.
    struct Fixed(&'static str);
    impl ValidationEngine for Fixed {
        fn validate(&self, _: &[u8]) -> Result<EngineOutput, EngineError> {
            let run = |name: &str, status| CheckRun {
                name: name.into(),
                kind: "STYLESHEET",
                sha256: None,
                status,
            };
            let last = if self.0 == "STOPPED" {
                CheckStatus::NotRun
            } else {
                CheckStatus::Ran
            };
            let found = matches!(self.0, "FATAL" | "WARNING" | "INFO").then(|| Finding {
                source: "SCHEMATRON",
                rule_id: Some("XX-01".into()),
                severity: self.0,
                stylesheet: "S".into(),
                location: Some("/Invoice/Secret Name".into()),
                line: None,
                column: None,
                bt: vec![],
                message: "of Secret  Name and Secret Name".into(),
                explanation: None,
            });
            Ok(EngineOutput {
                scenario: None,
                checks: vec![
                    run("schema", CheckStatus::Ran),
                    run("one", CheckStatus::Ran),
                    run("two", last),
                ],
                findings: found.into_iter().collect(),
            })
        }
    }
    fn rules(version: &str, says: &'static str) -> Rules {
        let info = RulesInfo {
            release: version.into(),
            sources: vec![],
            stylesheets: vec![],
        };
        Rules {
            profile: load_profile(&format!("peppol@{version}"), &Choice::default()).unwrap(),
            info,
            engines: vec![Box::new(Fixed(says))],
        }
    }

    #[test]
    fn only_a_real_doctype_is_refused() {
        let code = |xml: &str| parse(xml.as_bytes()).err().map(|e| e.code);
        for allowed in [
            "<!-- <!DOCTYPE a> --><a/>",
            "<a><!-- <!DOCTYPE a> --></a>",
            "<a><![CDATA[<!DOCTYPE a>]]></a>",
            "<?note <!DOCTYPE a>?><a/>",
        ] {
            assert_eq!(code(allowed), None, "{allowed}");
        }
        for refused in [
            "<!DOCTYPE a><a/>",
            "<!DOCTYPE a><",
            "<?xml version='1.0'?><!-- x -->\n<!DOCTYPE a><a/>",
            "<!DOCTYPE a [<!ENTITY x 'XX'>]><a>&x;</a>",
            "<!DOCTYPE a [<!ENTITY x SYSTEM 'file:///nonexistent'>]><a>&x;</a>",
        ] {
            assert_eq!(code(refused), Some("DOCTYPE_NOT_ALLOWED"), "{refused}");
        }
    }

    #[test]
    fn exit_code_and_changes_of_both_versions() {
        let xml = r#"<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"><PartyName><Name>Secret  Name</Name></PartyName></Invoice>"#;
        for (base, next, code, worse, change) in [
            ("NOTHING", "NOTHING", 0, 0, Some("")),
            ("NOTHING", "FATAL", 0, 1, Some("NEW")),
            ("WARNING", "FATAL", 0, 1, Some("STRICTER")),
            ("INFO", "WARNING", 0, 0, Some("STRICTER")),
            ("FATAL", "WARNING", 1, 1, Some("LOOSER")),
            ("FATAL", "NOTHING", 1, 1, Some("GONE")),
            ("FATAL", "FATAL", 1, 1, Some("")),
            ("NOTHING", "STOPPED", 0, 3, None),
            ("STOPPED", "FATAL", 3, 3, None),
        ] {
            let (now, later) = (rules("3.0.22", base), rules("3.1.0", next));
            for fail_on_next in [false, true] {
                let options = CheckOptions {
                    compare: Some(&later),
                    fail_on_next,
                    ..CheckOptions::default()
                };
                let input = Input::BufferedStdin(xml.as_bytes().to_vec());
                let report = check(&now, &[input], &options);
                assert_eq!(report.exit_code(), if fail_on_next { worse } else { code });
                let side = report.documents[0].compare.as_ref().unwrap();
                let names = side
                    .changes
                    .as_ref()
                    .map(|c| c.iter().map(|c| c.change).collect::<String>());
                assert_eq!(names.as_deref(), change, "{base} {next}");
                let text = render_text(&report, false);
                assert_eq!(text.contains("not compared: "), change.is_none());
                assert!(change.is_none_or(|c| text.contains(c)));
                assert_eq!(text.contains("the worse of"), fail_on_next);
                for output in [text, render_json(&report)] {
                    assert!(!output.contains("Secret"), "{base} {next}");
                }
            }
        }
    }
}
