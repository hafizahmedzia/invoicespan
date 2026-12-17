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
            _ => 5,
        }
    }
    pub fn hint(&self) -> &'static str {
        match self.code {
            "SHOW_VALUES_NOT_ALLOWED" => "omit --show-values to keep values and file names masked",
            "RULES_MISSING" | "RULES_CORRUPT" => "run \"ispan rules fetch peppol\"",
            "RULES_MISMATCH" => "check the installed engine and profile versions",
            "FETCH_FAILED" => "check the cache, source files and network, then try again",
            _ => "supported profile: peppol@3.0.22",
        }
    }
}
pub(crate) const FETCH_HELP: &str = "; run: ispan rules fetch peppol";
pub(crate) fn missing() -> Problem {
    Problem::new(
        "RULES_MISSING",
        format!("rules for peppol 3.0.22 not found{FETCH_HELP}"),
    )
}
pub(crate) fn corrupt() -> Problem {
    Problem::new(
        "RULES_CORRUPT",
        format!("rules cache is damaged{FETCH_HELP}"),
    )
}
pub(crate) fn mismatch() -> Problem {
    Problem::new("RULES_MISMATCH", "engine or rules version mismatch")
}
