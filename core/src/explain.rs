use crate::{Explanation, Finding, Profile};
use invoicespan_rules::RuleSet;

pub(crate) fn attach(findings: &mut [Finding], profile: &Profile, set: &RuleSet) {
    let pack = invoicespan_rules::explanations(profile, set);
    for finding in findings {
        if let Some((entry, terms)) = finding.rule_id.as_deref().and_then(|id| pack.get(id)) {
            finding.bt = terms.to_vec();
            finding.explanation = Some(Explanation {
                title: entry.title.clone(),
                why: entry.why.clone(),
                fix: entry.fix.clone(),
            });
        }
    }
}
