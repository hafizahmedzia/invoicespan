use crate::{Explanation, Finding, Profile};

pub(crate) fn attach(findings: &mut [Finding], profile: &Profile) {
    let pack = invoicespan_rules::explanations(profile);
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
