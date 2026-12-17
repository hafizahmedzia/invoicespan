use crate::*;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Info {
    pub name: &'static str,
    pub version: &'static str,
}
pub(crate) fn tool() -> Info {
    Info {
        name: "ispan",
        version: VERSION,
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Source {
    pub what: String,
    pub file: String,
    pub algorithm: String,
    pub digest: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct Sheet {
    pub name: String,
    pub version: String,
    pub sha256: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct RulesInfo {
    pub release: String,
    pub sources: Vec<Source>,
    pub stylesheets: Vec<Sheet>,
}
#[derive(Debug, Serialize)]
pub struct ProfileInfo {
    pub id: Option<String>,
    pub version: Option<String>,
    pub rules: Option<RulesInfo>,
}
impl ProfileInfo {
    pub(crate) fn requested(spec: Option<&str>) -> Self {
        let pair = spec.map(parts);
        Self {
            id: pair.map(|x| x.0.into()),
            version: pair.and_then(|x| x.1).map(Into::into),
            rules: None,
        }
    }
    pub(crate) fn loaded(p: &Profile, rules: Option<RulesInfo>) -> Self {
        Self {
            id: Some(p.id.clone()),
            version: Some(p.version.clone()),
            rules,
        }
    }
}

#[derive(Serialize)]
pub struct RulesList {
    pub schema_version: &'static str,
    pub tool: Info,
    pub cache_dir: Option<String>,
    pub profiles: Vec<Row>,
    pub run_error: Option<Problem>,
}
#[derive(Serialize)]
pub struct Row {
    pub id: String,
    pub version: String,
    pub status: &'static str,
    pub rules: Option<RulesInfo>,
    pub reason: Option<String>,
}
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CheckStatus {
    Ran,
    Failed,
    NotRun,
}
#[derive(Debug, Clone, Serialize)]
pub struct CheckRun {
    pub name: String,
    pub kind: &'static str,
    pub sha256: Option<String>,
    pub status: CheckStatus,
}
#[derive(Debug, Clone, Serialize)]
pub struct Explanation {
    pub title: String,
    pub why: String,
    pub fix: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub source: &'static str,
    pub rule_id: Option<String>,
    pub severity: &'static str,
    pub stylesheet: String,
    pub location: Option<String>,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub bt: Vec<String>,
    pub message: String,
    pub explanation: Option<Explanation>,
}
#[derive(Debug, Serialize)]
pub struct DocumentReport {
    pub input: usize,
    pub kind: &'static str,
    pub path: Option<String>,
    pub document_type: Option<&'static str>,
    pub verdict: Verdict,
    pub checks: Vec<CheckRun>,
    pub findings: Vec<Finding>,
    pub error: Option<Problem>,
}
impl DocumentReport {
    pub(crate) fn new(input: usize, kind: &'static str) -> Self {
        Self {
            input,
            kind,
            path: (kind == "STDIN").then(|| "<stdin>".to_owned()),
            document_type: None,
            verdict: Verdict::InputError,
            checks: vec![],
            findings: vec![],
            error: None,
        }
    }
    pub(crate) fn stop(mut self, v: Verdict, e: Problem) -> Self {
        self.verdict = v;
        self.error = Some(e);
        self
    }
}
#[derive(Default, Debug, Serialize)]
pub struct Summary {
    pub entries: usize,
    pub pass: usize,
    pub fail: usize,
    pub incomplete: usize,
    pub unsupported: usize,
    pub input_error: usize,
    pub findings: usize,
    pub explained_findings: usize,
    pub exit_code: u8,
}
impl Summary {
    fn count(docs: &[DocumentReport]) -> Self {
        let mut s = Self::default();
        for d in docs {
            s.entries += 1;
            s.exit_code = s.exit_code.max(d.verdict.exit());
            s.findings += d.findings.len();
            s.explained_findings += d
                .findings
                .iter()
                .filter(|f| f.explanation.is_some())
                .count();
            match d.verdict {
                Verdict::Pass => s.pass += 1,
                Verdict::Fail => s.fail += 1,
                Verdict::Unsupported => s.unsupported += 1,
                Verdict::Incomplete => s.incomplete += 1,
                Verdict::InputError => s.input_error += 1,
            }
        }
        s
    }
}
#[derive(Debug, Serialize)]
pub struct RunReport {
    pub schema_version: &'static str,
    pub tool: Info,
    pub engine: Info,
    pub profile: ProfileInfo,
    pub masked: bool,
    pub summary: Summary,
    pub documents: Vec<DocumentReport>,
    pub run_error: Option<Problem>,
}
impl RunReport {
    pub(crate) fn stopped(profile: ProfileInfo, error: RunError) -> Self {
        let mut r = Self::complete(profile, engine::info(), vec![]);
        r.summary.exit_code = error.exit();
        r.run_error = Some(error);
        r
    }
    pub(crate) fn complete(
        profile: ProfileInfo,
        engine: Info,
        documents: Vec<DocumentReport>,
    ) -> Self {
        let summary = Summary::count(&documents);
        Self {
            schema_version: "0",
            tool: tool(),
            engine,
            profile,
            masked: true,
            summary,
            documents,
            run_error: None,
        }
    }
    pub fn exit_code(&self) -> u8 {
        self.summary.exit_code
    }
}
