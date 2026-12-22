use crate::*;
use serde::Serialize;

/// Of every JSON object ispan prints (02 "V1: JSON Schema 1").
pub(crate) const SCHEMA_VERSION: &str = "1";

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
#[derive(Clone, Debug, Serialize, PartialEq)]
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
    /// `ARGUMENT`, `RULES_USE` or `DATE`.
    pub selected_by: Option<&'static str>,
    pub rules: Option<RulesInfo>,
}
impl ProfileInfo {
    /// What a refused `--profile` asked for, as far as this ispan knows it. Anything else is
    /// only what somebody typed or pasted, and stays out of the report.
    pub(crate) fn requested(spec: Option<&str>) -> Self {
        let (id, version) = spec.map(parts).unwrap_or_default();
        let known = |v: Option<&str>| {
            catalogue().is_ok_and(|c| {
                c.profile
                    .iter()
                    .any(|p| p.id == id && v.is_none_or(|v| p.version == v))
                    || (v.is_none() && c.unsupported.iter().any(|p| p.id == id))
            })
        };
        Self {
            id: known(None).then(|| id.into()),
            version: version.filter(|v| known(Some(v))).map(Into::into),
            selected_by: None,
            rules: None,
        }
    }
    pub(crate) fn loaded(p: &Profile, rules: Option<RulesInfo>) -> Self {
        Self {
            id: Some(p.id.clone()),
            version: Some(p.version.clone()),
            selected_by: Some(p.selected_by),
            rules,
        }
    }
}

#[derive(Serialize)]
pub struct RulesList {
    pub schema_version: &'static str,
    pub tool: Info,
    pub cache_dir: Option<String>,
    /// What `ispan rules use` recorded.
    pub selection: Vec<Selected>,
    pub profiles: Vec<Row>,
    pub run_error: Option<Problem>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Selected {
    pub id: String,
    pub version: String,
}
#[derive(Serialize)]
pub struct Row {
    pub id: String,
    pub version: String,
    pub status: &'static str,
    /// Whether `--profile <id>` without a version uses this one today.
    pub selected: bool,
    pub mandatory_from: Option<String>,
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
    /// The scenario of the rule set that matched, where the profile has scenarios.
    pub scenario: Option<String>,
    pub verdict: Verdict,
    pub checks: Vec<CheckRun>,
    pub findings: Vec<Finding>,
    pub error: Option<Problem>,
    /// The same document under the version of `RunReport::compare`.
    pub compare: Option<DocumentCompare>,
}
impl DocumentReport {
    pub(crate) fn new(input: usize, kind: &'static str) -> Self {
        Self {
            input,
            kind,
            path: (kind == "STDIN").then(|| "<stdin>".to_owned()),
            document_type: None,
            scenario: None,
            verdict: Verdict::InputError,
            checks: vec![],
            findings: vec![],
            error: None,
            compare: None,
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
    pub info: usize,
    pub explained_findings: usize,
    pub exit_code: u8,
}
impl Summary {
    fn count<'a>(documents: impl Iterator<Item = (Verdict, &'a [Finding])>) -> Self {
        let mut s = Self::default();
        for (verdict, findings) in documents {
            s.entries += 1;
            s.exit_code = s.exit_code.max(verdict.exit());
            s.findings += findings.len();
            s.info += findings.iter().filter(|f| f.severity == "INFO").count();
            s.explained_findings += findings.iter().filter(|f| f.explanation.is_some()).count();
            match verdict {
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
/// The other version of the profile that this run was compared with.
#[derive(Debug, Serialize)]
pub struct CompareInfo {
    pub version: String,
    pub mandatory_from: Option<String>,
    pub rules: Option<RulesInfo>,
    pub fail_on_next: bool,
    pub summary: Summary,
}
impl CompareInfo {
    pub(crate) fn new(p: &Profile, fail_on_next: bool, rules: Option<&Rules>) -> Self {
        Self {
            version: p.version.clone(),
            mandatory_from: p.mandatory_from.clone(),
            rules: rules.map(|r| r.info.clone()),
            fail_on_next,
            summary: Summary::default(),
        }
    }
}
#[derive(Debug, Serialize)]
pub struct DocumentCompare {
    pub verdict: Verdict,
    pub checks: Vec<CheckRun>,
    pub findings: Vec<Finding>,
    pub error: Option<Problem>,
    /// `None`: a check of one side did not run, so the difference is not known.
    pub changes: Option<Vec<Change>>,
}
#[derive(Debug, Serialize)]
pub struct Change {
    /// `NEW`, `GONE`, `STRICTER` or `LOOSER`.
    pub change: &'static str,
    pub rule_id: Option<String>,
    pub location: Option<String>,
    pub bt: Vec<String>,
    pub base_severity: Option<&'static str>,
    pub next_severity: Option<&'static str>,
}
/// Advice that changes neither a verdict nor the exit code.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Notice {
    pub code: &'static str,
    pub message: String,
}
#[derive(Debug, Serialize)]
pub struct RunReport {
    pub schema_version: &'static str,
    pub tool: Info,
    pub engine: Info,
    pub profile: ProfileInfo,
    pub masked: bool,
    pub notices: Vec<Notice>,
    pub compare: Option<CompareInfo>,
    pub summary: Summary,
    pub documents: Vec<DocumentReport>,
    pub run_error: Option<Problem>,
}
impl RulesInfo {
    /// The date KoSIT gives a validator configuration: `3.0.2` alone names several.
    pub(crate) fn configuration(&self) -> Option<&str> {
        let name = self.sources.first()?.file.strip_suffix(".zip")?;
        name.get(name.len().checked_sub(10)?..)
            .filter(|_| name.contains("-validator-configuration-"))
    }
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
        let summary = Summary::count(documents.iter().map(|d| (d.verdict, &d.findings[..])));
        Self {
            schema_version: SCHEMA_VERSION,
            tool: tool(),
            engine,
            profile,
            masked: true,
            notices: vec![],
            compare: None,
            summary,
            documents,
            run_error: None,
        }
    }
    /// Adds the other version. A document that stopped before the rules counts for both.
    pub(crate) fn compared(&mut self, mut info: CompareInfo) {
        info.summary = Summary::count(self.documents.iter().map(|d| match &d.compare {
            Some(next) => (next.verdict, &next.findings[..]),
            None => (d.verdict, &d.findings[..]),
        }));
        if info.fail_on_next {
            self.summary.exit_code = self.summary.exit_code.max(info.summary.exit_code);
        }
        self.compare = Some(info);
    }
    pub fn exit_code(&self) -> u8 {
        self.summary.exit_code
    }
}
