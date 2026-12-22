mod einvoice;
mod policy;
use crate::*;
pub(crate) use einvoice::{cache_dir, info};
pub use einvoice::{fetch_rules, list_rules, load_rules};
use std::path::Path;
pub struct Rules {
    pub(crate) profile: Profile,
    pub(crate) info: RulesInfo,
    /// One for each of `profile.rule_set`, in the same order.
    pub(crate) engines: Vec<Box<dyn ValidationEngine>>,
}
pub(crate) trait ValidationEngine: Send + Sync {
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
/// One version that `ispan rules update` looked at.
pub struct Update {
    pub profile: Profile,
    /// It was ready before, so nothing was downloaded or changed.
    pub already: bool,
    pub result: Result<RulesInfo, RunError>,
}
/// Every version of `id`, or of all profiles, that this ispan supports. One failure does
/// not stop the others, and a ready pack is never touched (BR-19). `before` hears of each
/// version that needs a download, before it starts.
pub fn update_rules(
    id: Option<&str>,
    dir: Option<&Path>,
    mut before: impl FnMut(&Profile),
) -> Result<Vec<Update>, RunError> {
    if let Some(id) = id {
        if parts(id).1.is_some() {
            return Err(Problem::new(
                "BAD_ARGUMENT",
                "rules update takes a profile without a version; for one version use rules fetch",
            ));
        }
        load_profile(id, &Choice::default())?;
    }
    let all = catalogue()?.profile.into_iter();
    Ok(all
        .filter(|p| id.is_none_or(|id| p.id == id))
        .map(|data| {
            let profile = Profile {
                data,
                selected_by: "ARGUMENT",
            };
            let already = einvoice::is_ready(&profile, dir);
            if !already {
                before(&profile);
            }
            Update {
                already,
                result: fetch_rules(&profile, dir, None),
                profile,
            }
        })
        .collect())
}
