mod einvoice;
mod policy;
use crate::*;
pub(crate) use einvoice::info;
pub use einvoice::{fetch_rules, list_rules, load_rules};
use std::path::Path;
pub struct Rules {
    pub(crate) profile: Profile,
    pub(crate) adapter: Box<dyn ValidationEngine>,
}
pub(crate) trait ValidationEngine: Send + Sync {
    fn info(&self) -> Info;
    fn rules(&self) -> &RulesInfo;
    fn validate(&self, xml: &[u8]) -> Result<EngineOutput, EngineError>;
}
pub(crate) enum EngineError {
    NotXml,
    TooDeep,
    /// The rule set does not apply to this document (V1-C).
    WrongProfile,
    Failed,
}
pub(crate) struct EngineOutput {
    pub scenario: Option<String>,
    pub checks: Vec<CheckRun>,
    pub findings: Vec<Finding>,
}
