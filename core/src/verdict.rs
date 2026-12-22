use crate::Profile;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Verdict {
    Pass,
    Fail,
    InputError,
    Incomplete,
    Unsupported,
}
impl Verdict {
    pub fn exit(self) -> u8 {
        match self {
            Self::Pass => 0,
            Self::Fail => 1,
            Self::InputError => 2,
            Self::Incomplete => 3,
            Self::Unsupported => 4,
        }
    }
}

#[derive(Clone, Debug, Serialize, thiserror::Error)]
#[error("{message}")]
pub struct Problem {
    pub code: &'static str,
    pub message: String,
    #[serde(skip)]
    pub fetch_cause: Option<FetchCause>,
    /// The `id@version` a rules problem is about, for the hint.
    #[serde(skip)]
    pub subject: Option<String>,
}
pub type RunError = Problem;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FetchCause {
    Network {
        host: Option<&'static str>,
        status: Option<u16>,
    },
    Hash,
    Source,
    Cache,
}

impl std::fmt::Display for FetchCause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Hash => f.write_str("hash"),
            Self::Source => f.write_str("source"),
            Self::Cache => f.write_str("cache"),
            Self::Network { host, status } => match (host, status) {
                (Some(h), Some(n)) => write!(f, "network (HTTP {n} from {h})"),
                (Some(h), None) => write!(f, "network ({h})"),
                (None, Some(n)) => write!(f, "network (HTTP {n})"),
                _ => f.write_str("network"),
            },
        }
    }
}

impl Problem {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            fetch_cause: None,
            subject: None,
        }
    }
    pub fn exit(&self) -> u8 {
        match self.code {
            "NOT_SUPPORTED" => 4,
            "SHOW_VALUES_NOT_ALLOWED"
            | "BAD_ARGUMENT"
            | "EMPTY_INPUT"
            | "READ_FAILED"
            | "TOO_LARGE"
            | "NOT_XML"
            | "TOO_DEEP"
            | "UNSUPPORTED_ENCODING"
            | "DOCTYPE_NOT_ALLOWED" => 2,
            "ENGINE_FAILED" | "INCOMPLETE" => 3,
            "PROFILE_MISMATCH" => 1,
            _ => 5,
        }
    }
    pub fn hint(&self) -> String {
        match (self.code, &self.subject) {
            ("SHOW_VALUES_NOT_ALLOWED", _) => {
                "omit --show-values to keep values and file names masked".into()
            }
            ("RULES_MISSING" | "RULES_CORRUPT", Some(spec)) => {
                format!("run \"ispan rules fetch {spec}\"")
            }
            ("RULES_MISSING" | "RULES_CORRUPT", None) => {
                "set ISPAN_RULES_DIR to a folder ispan can use".into()
            }
            ("RULES_SELECTION", _) => {
                "run \"ispan rules use <ID>\" to go back to the default version".into()
            }
            ("RULES_MISMATCH", _) => "check the installed engine and profile versions".into(),
            ("FETCH_FAILED", _) => {
                "check the cache, source files and network, then try again".into()
            }
            _ => "see \"ispan check --help\" and \"ispan rules list\"".into(),
        }
    }
    /// The message without the command that the hint line repeats.
    pub fn summary(&self) -> &str {
        self.message
            .split_once(FETCH_HELP)
            .map_or(self.message.as_str(), |(text, _)| text)
    }
}
const FETCH_HELP: &str = "; run: ispan rules fetch ";
fn rules_problem(code: &'static str, text: String, p: &Profile) -> Problem {
    let spec = p.spec();
    let mut problem = Problem::new(code, format!("{text}{FETCH_HELP}{spec}"));
    problem.subject = Some(spec);
    problem
}
pub(crate) fn missing(p: &Profile) -> Problem {
    let text = format!("rules for {} {} not found", p.id, p.version);
    rules_problem("RULES_MISSING", text, p)
}
pub(crate) fn corrupt(p: &Profile) -> Problem {
    rules_problem("RULES_CORRUPT", "rules cache is damaged".into(), p)
}
pub(crate) fn mismatch() -> Problem {
    Problem::new("RULES_MISMATCH", "engine or rules version mismatch")
}
