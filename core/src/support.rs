//! What a user may send to somebody else to repeat a problem: only the fields listed here.
//! A new field of the run report does not get in by itself.
use crate::{location, *};
use serde::Serialize;

#[derive(Serialize)]
pub struct SupportReport<'a> {
    pub schema_version: &'static str,
    /// Always `SUPPORT`: tells this object from the report of `--format json` alone.
    pub report: &'static str,
    pub tool: &'a Info,
    pub platform: Platform,
    pub engine: &'a Info,
    pub profile: SupportProfile<'a>,
    pub notices: &'a [Notice],
    pub compare: Option<SupportCompare<'a>>,
    pub summary: &'a Summary,
    pub documents: Vec<SupportDocument<'a>>,
    pub run_error: Option<&'a Problem>,
}
#[derive(Serialize)]
pub struct Platform {
    pub os: &'static str,
    pub arch: &'static str,
}
/// Empty when no supported profile was named: then the text is only what the user typed.
#[derive(Default, Serialize)]
pub struct SupportProfile<'a> {
    pub id: Option<&'a str>,
    pub version: Option<&'a str>,
    pub selected_by: Option<&'static str>,
    pub rules: Option<&'a RulesInfo>,
}
#[derive(Serialize)]
pub struct SupportCompare<'a> {
    pub version: &'a str,
    pub rules: Option<&'a RulesInfo>,
    pub fail_on_next: bool,
    pub summary: &'a Summary,
}
#[derive(Serialize)]
pub struct SupportDocument<'a> {
    pub input: usize,
    pub kind: &'static str,
    pub document_type: Option<&'static str>,
    pub scenario: Option<&'a str>,
    #[serde(flatten)]
    pub result: SupportResult<'a>,
    pub compare: Option<SupportResult<'a>>,
}
/// What one version of the rules says about a document.
#[derive(Serialize)]
pub struct SupportResult<'a> {
    pub verdict: Verdict,
    pub checks: &'a [CheckRun],
    pub findings: Vec<SupportFinding<'a>>,
    /// Always one of our own texts.
    pub error: Option<&'a Problem>,
}
#[derive(Serialize)]
pub struct SupportFinding<'a> {
    pub source: &'static str,
    pub rule_id: Option<&'a str>,
    pub severity: &'static str,
    pub stylesheet: &'a str,
    /// Element names and positions. `None` when the engine gave anything else.
    pub location: Option<String>,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub bt: &'a [String],
    /// Of our explanation. The message of the rule stays out: it can quote the invoice.
    pub title: Option<&'a str>,
}

impl<'a> SupportReport<'a> {
    pub fn new(report: &'a RunReport) -> Self {
        let known = report.profile.selected_by.is_some();
        Self {
            schema_version: report.schema_version,
            report: "SUPPORT",
            tool: &report.tool,
            platform: Platform {
                os: std::env::consts::OS,
                arch: std::env::consts::ARCH,
            },
            engine: &report.engine,
            profile: if known {
                SupportProfile {
                    id: report.profile.id.as_deref(),
                    version: report.profile.version.as_deref(),
                    selected_by: report.profile.selected_by,
                    rules: report.profile.rules.as_ref(),
                }
            } else {
                SupportProfile::default()
            },
            notices: &report.notices,
            compare: report.compare.as_ref().map(|c| SupportCompare {
                version: &c.version,
                rules: c.rules.as_ref(),
                fail_on_next: c.fail_on_next,
                summary: &c.summary,
            }),
            summary: &report.summary,
            documents: report.documents.iter().map(document).collect(),
            run_error: report.run_error.as_ref(),
        }
    }
    /// The command that repeats the run on another invoice.
    pub fn command(&self) -> Option<String> {
        let (id, version) = (self.profile.id?, self.profile.version?);
        let mut command = format!("ispan check FILE --profile {id}@{version}");
        if let Some(next) = &self.compare {
            command.push_str(" --compare ");
            command.push_str(next.version);
            if next.fail_on_next {
                command.push_str(" --fail-on-next");
            }
        }
        Some(command)
    }
}
fn document(d: &DocumentReport) -> SupportDocument<'_> {
    SupportDocument {
        input: d.input,
        kind: d.kind,
        document_type: d.document_type,
        scenario: d.scenario.as_deref(),
        result: result(d.verdict, &d.checks, &d.findings, d.error.as_ref()),
        compare: d
            .compare
            .as_ref()
            .map(|c| result(c.verdict, &c.checks, &c.findings, c.error.as_ref())),
    }
}
fn result<'a>(
    verdict: Verdict,
    checks: &'a [CheckRun],
    findings: &'a [Finding],
    error: Option<&'a Problem>,
) -> SupportResult<'a> {
    let finding = |f: &'a Finding| SupportFinding {
        source: f.source,
        rule_id: f.rule_id.as_deref(),
        severity: f.severity,
        stylesheet: &f.stylesheet,
        location: f.location.as_deref().and_then(|text| {
            if f.source == "SCHEMA" {
                Some(location::known(text).to_owned())
            } else {
                location::short(text)
            }
        }),
        line: f.line,
        column: f.column,
        bt: &f.bt,
        title: f.explanation.as_ref().map(|e| e.title.as_str()),
    };
    SupportResult {
        verdict,
        checks,
        findings: findings.iter().map(finding).collect(),
        error,
    }
}
