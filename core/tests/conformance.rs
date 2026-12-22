//! The rules directory is unpacked by CI outside the working tree.
use invoicespan_core::*;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Default, Debug)]
struct Totals {
    cases: usize,
    ran: usize,
    invoices: usize,
    credit_notes: usize,
    order: usize,
    expected: usize,
    met: usize,
    false_pass: usize,
    false_reject: usize,
    wrong_severity: usize,
    incomplete: usize,
}
impl Totals {
    fn green(&self) -> bool {
        self.ran > 0
            && self.cases == self.ran + self.order
            && self.ran == self.invoices + self.credit_notes
            && self.expected >= self.ran
            && self.met == self.expected
            && self.false_pass + self.false_reject + self.wrong_severity + self.incomplete == 0
    }
    fn assess(&mut self, doc: &DocumentReport, expected: &[(&str, &str)]) {
        self.cases += 1;
        self.ran += 1;
        self.expected += expected.len();
        assert!(!expected.is_empty());
        if !matches!(doc.verdict, Verdict::Pass | Verdict::Fail)
            || doc.checks.len() != 3
            || doc.checks.iter().any(|c| c.status != CheckStatus::Ran)
        {
            self.incomplete += 1;
            return;
        }
        for &(kind, id) in expected {
            let mut matches = doc
                .findings
                .iter()
                .filter(|f| f.rule_id.as_deref() == Some(id))
                .peekable();
            let present = matches.peek().is_some();
            match kind {
                "success" if present => self.false_reject += 1,
                "success" => self.met += 1,
                "error" | "warning" if !present => self.false_pass += 1,
                "error" | "warning" => {
                    let level = if kind == "error" { "FATAL" } else { "WARNING" };
                    if matches.any(|f| f.severity == level) {
                        self.met += 1
                    } else {
                        self.wrong_severity += 1
                    }
                }
                _ => panic!("unrecognised expectation"),
            }
        }
    }
}
#[cfg(test)]
fn remove_peppol(doc: &mut DocumentReport) {
    let c = doc
        .checks
        .iter_mut()
        .find(|c| c.name == "PEPPOL-EN16931-UBL")
        .unwrap();
    c.status = CheckStatus::NotRun;
    c.sha256 = None;
    doc.findings.retain(|f| f.stylesheet != c.name);
}

fn files(root: &Path) -> Vec<PathBuf> {
    let mut result = vec![];
    for dir in fs::read_dir(root).unwrap() {
        let dir = dir.unwrap();
        if !dir.file_name().to_string_lossy().starts_with("unit-UBL-") {
            continue;
        }
        for file in fs::read_dir(dir.path()).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_some_and(|e| e == "xml") {
                result.push(path)
            }
        }
    }
    result.sort();
    result
}
/// Documents and expectations of one official release, counted from its files.
struct Release {
    profile: &'static str,
    dir: &'static str,
    counts: (usize, usize, usize, usize),
    /// Every fatal rule that is reported must carry an explanation.
    explained: bool,
}
#[test]
#[ignore = "requires the pinned official tests and verified rules; mandatory in conformance CI"]
fn official_cases_3_0_22() {
    official_cases(&Release {
        profile: "peppol@3.0.22",
        dir: "ISPAN_CONFORMANCE_DIR",
        counts: (581, 93, 4, 683),
        explained: true,
    });
}
#[test]
#[ignore = "requires the pinned official tests and verified rules; mandatory in conformance CI"]
fn official_cases_3_1_0() {
    official_cases(&Release {
        profile: "peppol@3.1.0",
        dir: "ISPAN_CONFORMANCE_DIR_3_1_0",
        counts: (617, 94, 4, 762),
        explained: false,
    });
}
fn official_cases(release: &Release) {
    let dir = PathBuf::from(std::env::var_os(release.dir).unwrap());
    let cache = PathBuf::from(std::env::var_os("ISPAN_RULES_DIR").unwrap());
    let rules = load_rules(
        &load_profile(release.profile, &Choice::today()).unwrap(),
        Some(&cache),
    )
    .unwrap();
    let mut totals = Totals::default();
    let (mut removed, mut changed) = (false, false);
    for path in files(&dir) {
        let text = fs::read_to_string(&path).unwrap();
        let xml = roxmltree::Document::parse(&text).unwrap();
        for test in xml
            .root_element()
            .children()
            .filter(|n| n.tag_name().name() == "test")
        {
            let mut children = test.children().filter(|n| n.is_element());
            let assertion = children.next().unwrap();
            assert_eq!(assertion.tag_name().name(), "assert");
            let invoice = children.next().unwrap();
            assert!(children.next().is_none());
            match invoice.tag_name().name() {
                "Order" => {
                    totals.order += 1;
                    totals.cases += 1;
                    continue;
                }
                "Invoice" => totals.invoices += 1,
                "CreditNote" => totals.credit_notes += 1,
                _ => panic!("unknown document type"),
            }
            let expected: Vec<_> = assertion
                .children()
                .filter(|n| n.is_element() && n.tag_name().name() != "description")
                .map(|n| (n.tag_name().name(), n.text().unwrap().trim()))
                .collect();
            let input = Input::BufferedStdin(text.as_bytes()[invoice.range()].to_owned());
            let mut report = check(&rules, &[input], &CheckOptions::default());
            let doc = &mut report.documents[0];
            assert!(
                !release.explained
                    || doc
                        .findings
                        .iter()
                        .filter(|f| f.source == "SCHEMATRON" && f.severity == "FATAL")
                        .all(|f| f.explanation.is_some()),
                "a fatal rule without explanation in case {}",
                totals.cases
            );
            let before = totals.met;
            totals.assess(doc, &expected);
            if totals.met - before != expected.len() {
                eprintln!("case {} {:?} failed", totals.cases, expected);
            }
            if !removed && expected.contains(&("success", "PEPPOL-EN16931-R001")) {
                assert_eq!(doc.verdict, Verdict::Fail);
                assert_eq!(totals.met - before, expected.len());
                remove_peppol(doc);
                let mut bad = Totals::default();
                bad.assess(doc, &expected);
                assert!(!bad.green());
                assert_eq!(bad.incomplete, 1);
                removed = true;
            } else if !changed
                && let Some(&(_, id)) = expected.iter().find(|(kind, _)| *kind == "warning")
            {
                for f in doc
                    .findings
                    .iter_mut()
                    .filter(|f| f.rule_id.as_deref() == Some(id))
                {
                    f.severity = "FATAL";
                }
                let mut bad = Totals::default();
                bad.assess(doc, &expected);
                assert!(!bad.green());
                assert_eq!(bad.wrong_severity, 1);
                changed = true;
            }
        }
    }
    eprintln!(
        "{} {totals:?} missing_stylesheet_rejected={removed} wrong_severity_rejected={changed}",
        release.profile
    );
    assert!(totals.green() && removed && changed);
    assert_eq!(
        (
            totals.invoices,
            totals.credit_notes,
            totals.order,
            totals.expected
        ),
        release.counts
    );
}
#[test]
fn rejects_empty_and_partial_results() {
    assert!(!Totals::default().green());
    let mut t = Totals {
        ran: 1,
        invoices: 1,
        cases: 1,
        expected: 1,
        met: 1,
        ..Totals::default()
    };
    assert!(t.green());
    t.cases += 1;
    assert!(!t.green());
    t.cases = 1;
    t.expected = 2;
    assert!(!t.green());
}
