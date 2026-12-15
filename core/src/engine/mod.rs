mod einvoice;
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
    Failed,
}
pub(crate) struct EngineOutput {
    pub checks: Vec<CheckRun>,
    pub findings: Vec<Finding>,
}
