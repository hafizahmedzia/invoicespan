use crate::*;
pub fn render_json(report: &RunReport) -> String {
    json(report)
}
pub fn render_support_json(report: &SupportReport<'_>) -> String {
    json(report)
}
fn json<T: serde::Serialize>(value: &T) -> String {
    // Reports contain only finite integers, strings, lists and structs.
    serde_json::to_string(value).unwrap_or_default()
}
impl RulesList {
    pub fn json(&self) -> String {
        json(self)
    }
}
