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
pub struct CheckOptions {
    /// Only the CLI determines terminal eligibility. Library callers must explicitly opt in.
    pub show_values: bool,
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
    if text.contains("<!DOCTYPE") {
        return Err(Problem::new(
            "DOCTYPE_NOT_ALLOWED",
            "DOCTYPE is not allowed",
        ));
    }
    let doc = Document::parse(text).map_err(|e| {
        let pos = e.pos();
        Problem::new("NOT_XML", format!("invalid XML at {}:{}", pos.row, pos.col))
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
    show_values: bool,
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
    if !rules.profile.documents.iter().any(|d| d == ty) {
        let label = match ty {
            "UBL_INVOICE" => "UBL Invoice",
            "UBL_CREDIT_NOTE" => "UBL Credit Note",
            "CII" => "CII",
            _ => "document type",
        };
        return d.stop(
            Verdict::Unsupported,
            Problem::new(
                "NOT_SUPPORTED",
                format!("{label} is not supported in this version"),
            ),
        );
    }
    let mask = (!show_values).then(|| Mask::collect(&doc));
    drop(doc);
    let out = match rules.adapter.validate(&bytes) {
        Ok(x) => x,
        Err(EngineError::NotXml) => return d.stop(Verdict::InputError, xml_error()),
        Err(EngineError::TooDeep) => return d.stop(Verdict::InputError, depth_error()),
        Err(EngineError::WrongProfile) => {
            return d.stop(
                Verdict::Fail,
                Problem::new("PROFILE_MISMATCH", rules.profile.mismatch_text()),
            );
        }
        Err(EngineError::Failed) => {
            return d.stop(
                Verdict::Incomplete,
                Problem::new("ENGINE_FAILED", "engine failed"),
            );
        }
    };
    d.scenario = out.scenario;
    d.checks = out.checks;
    d.findings = out.findings;
    if let Some(mask) = mask {
        for f in &mut d.findings {
            f.message = mask.apply(std::mem::take(&mut f.message));
            f.location = f
                .location
                .take()
                .filter(|s| !s.is_empty())
                .map(|s| mask.apply(s));
        }
    }
    crate::explain::attach(&mut d.findings, &rules.profile);
    if d.checks.len() != 1 + rules.profile.stylesheets.len()
        || d.checks.iter().any(|c| c.status != CheckStatus::Ran)
    {
        return d.stop(
            Verdict::Incomplete,
            Problem::new("INCOMPLETE", "validation did not finish"),
        );
    }
    d.verdict = if d
        .findings
        .iter()
        .any(|f| f.severity == "FATAL" || f.source == "SCHEMA")
    {
        Verdict::Fail
    } else {
        Verdict::Pass
    };
    d
}
pub fn check(rules: &Rules, inputs: &[Input], opts: &CheckOptions) -> RunReport {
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
                Entry::File(p) => (
                    "FILE",
                    fs::File::open(p).map_err(|_| unreadable()).and_then(read),
                ),
                Entry::FolderError(_, e) => ("FOLDER", Err(e)),
            };
            let mut doc = process(rules, i + 1, kind, data, opts.show_values);
            if path.is_some() {
                doc.path = path
            }
            doc
        })
        .collect();
    let mut report = RunReport::complete(
        ProfileInfo::loaded(&rules.profile, Some(rules.adapter.rules().clone())),
        rules.adapter.info(),
        documents,
    );
    report.masked = !opts.show_values;
    report
}
