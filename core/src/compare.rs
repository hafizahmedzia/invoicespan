//! What changes for a document when another version of the same profile applies (BR-16).
use crate::*;
use std::collections::HashMap;

/// One difference: its name, and the finding on each side.
pub(crate) type Difference = (&'static str, Option<usize>, Option<usize>);

/// Every check of a version ran, so its list of findings is the whole truth.
fn complete(verdict: Verdict, checks: &[CheckRun]) -> bool {
    matches!(verdict, Verdict::Pass | Verdict::Fail)
        && !checks.is_empty()
        && checks.iter().all(|c| c.status == CheckStatus::Ran)
}
fn rank(f: &Finding) -> u8 {
    match f.severity {
        "INFO" => 0,
        "WARNING" => 1,
        _ => 2,
    }
}
/// The same rule at the same place is the same finding, however its text or its severity
/// changed. A rule can fire several times at one place, so equal keys pair off in order.
type Key<'a> = (&'static str, Option<&'a str>, Option<&'a str>);
fn key(f: &Finding) -> Key<'_> {
    (f.source, f.rule_id.as_deref(), f.location.as_deref())
}

pub(crate) fn differences(base: &[Finding], next: &[Finding]) -> Vec<Difference> {
    let mut before: HashMap<_, Vec<usize>> = HashMap::new();
    for (i, f) in base.iter().enumerate().rev() {
        before.entry(key(f)).or_default().push(i);
    }
    let mut found: Vec<Difference> = vec![];
    for (j, f) in next.iter().enumerate() {
        match before.get_mut(&key(f)).and_then(Vec::pop) {
            None => found.push(("NEW", None, Some(j))),
            Some(i) if rank(&base[i]) < rank(f) => found.push(("STRICTER", Some(i), Some(j))),
            Some(i) if rank(&base[i]) > rank(f) => found.push(("LOOSER", Some(i), Some(j))),
            Some(_) => {}
        }
    }
    let mut gone: Vec<usize> = before.into_values().flatten().collect();
    gone.sort_unstable();
    found.extend(gone.into_iter().map(|i| ("GONE", Some(i), None)));
    let order = |name| {
        ["NEW", "STRICTER", "LOOSER", "GONE"]
            .iter()
            .position(|n| *n == name)
    };
    found.sort_by_key(|d| order(d.0));
    found
}

/// `None` when either side did not finish: "no difference" would then be a guess.
pub(crate) fn changes(base: &DocumentReport, next: &DocumentCompare) -> Option<Vec<Change>> {
    if !complete(base.verdict, &base.checks) || !complete(next.verdict, &next.checks) {
        return None;
    }
    let changes = differences(&base.findings, &next.findings)
        .into_iter()
        .filter_map(|(change, i, j)| {
            let (old, new) = (i.map(|i| &base.findings[i]), j.map(|j| &next.findings[j]));
            let shown = new.or(old)?;
            Some(Change {
                change,
                rule_id: shown.rule_id.clone(),
                location: shown.location.clone(),
                bt: shown.bt.clone(),
                base_severity: old.map(|f| f.severity),
                next_severity: new.map(|f| f.severity),
            })
        });
    Some(changes.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(rule: &str, place: &str, severity: &'static str) -> Finding {
        Finding {
            source: "SCHEMATRON",
            rule_id: Some(rule.into()),
            severity,
            stylesheet: "S".into(),
            location: Some(place.into()),
            line: None,
            column: None,
            bt: vec![],
            message: format!("{severity} text"),
            explanation: None,
        }
    }

    #[test]
    fn four_kinds_in_order_of_urgency() {
        let base = [
            finding("GONE-1", "/a", "FATAL"),
            finding("SAME-1", "/a", "FATAL"),
            finding("LESS-1", "/a", "FATAL"),
            finding("MORE-1", "/a", "WARNING"),
            finding("MORE-2", "/a", "INFO"),
        ];
        let next = [
            finding("MORE-1", "/a", "FATAL"),
            finding("MORE-2", "/a", "WARNING"),
            finding("LESS-1", "/a", "WARNING"),
            finding("SAME-1", "/a", "FATAL"),
            finding("NEW-1", "/a", "WARNING"),
        ];
        assert_eq!(
            differences(&base, &next),
            [
                ("NEW", None, Some(4)),
                ("STRICTER", Some(3), Some(0)),
                ("STRICTER", Some(4), Some(1)),
                ("LOOSER", Some(2), Some(2)),
                ("GONE", Some(0), None),
            ]
        );
        assert_eq!(differences(&base, &base), []);
    }

    #[test]
    fn repeats_and_places_are_counted() {
        let (a, b) = (finding("R-1", "/a", "FATAL"), finding("R-1", "/b", "FATAL"));
        // Moved to another line: one gone, one new.
        assert_eq!(
            differences(std::slice::from_ref(&a), std::slice::from_ref(&b)),
            [("NEW", None, Some(0)), ("GONE", Some(0), None)]
        );
        // Twice before, once now.
        assert_eq!(
            differences(&[a.clone(), a.clone()], std::slice::from_ref(&a)),
            [("GONE", Some(1), None)]
        );
        assert_eq!(
            differences(std::slice::from_ref(&a), &[a.clone(), a.clone()]),
            [("NEW", None, Some(1))]
        );
    }

    #[test]
    fn an_unfinished_side_has_no_difference_to_show() {
        let run = |status| CheckRun {
            name: "S".into(),
            kind: "STYLESHEET",
            sha256: None,
            status,
        };
        let side = |verdict, checks: Vec<CheckRun>| DocumentCompare {
            verdict,
            checks,
            findings: vec![],
            error: None,
            changes: None,
        };
        let document = |verdict, checks: Vec<CheckRun>| {
            let mut d = DocumentReport::new(1, "FILE");
            (d.verdict, d.checks) = (verdict, checks);
            d
        };
        let ran = || vec![run(CheckStatus::Ran)];
        let good = document(Verdict::Pass, ran());
        assert!(changes(&good, &side(Verdict::Fail, ran())).is_some_and(|c| c.is_empty()));
        for (verdict, checks) in [
            (Verdict::Incomplete, ran()),
            (Verdict::Incomplete, vec![]),
            (Verdict::Fail, vec![]),
            (Verdict::Pass, vec![run(CheckStatus::NotRun)]),
            (Verdict::Pass, vec![run(CheckStatus::Failed)]),
        ] {
            assert!(changes(&good, &side(verdict, checks.clone())).is_none());
            assert!(changes(&document(verdict, checks), &side(Verdict::Pass, ran())).is_none());
        }
    }
}
