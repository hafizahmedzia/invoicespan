use super::{Profile, RuleSet};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};

struct Embedded {
    explanations: (&'static str, &'static str),
    bt_map: (&'static str, &'static str),
    pack: OnceLock<Pack>,
}
macro_rules! embed {
    ($name:literal) => {
        Embedded {
            explanations: (
                concat!("explanations/", $name, ".toml"),
                include_str!(concat!("../explanations/", $name, ".toml")),
            ),
            bt_map: (
                concat!("bt-map/", $name, ".toml"),
                include_str!(concat!("../bt-map/", $name, ".toml")),
            ),
            pack: OnceLock::new(),
        }
    };
}
static PACKS: [Embedded; 6] = [
    embed!("peppol-3.0.22"),
    embed!("peppol-3.1.0"),
    embed!("xrechnung-3.0.2"),
    embed!("cii/xrechnung-3.0.2"),
    embed!("en16931-1.3.16"),
    embed!("cii/en16931-1.3.16"),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File<T> {
    schema: u32,
    profile: String,
    version: String,
    rule: BTreeMap<String, T>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    stylesheet: String,
    pub title: String,
    pub why: String,
    pub fix: String,
    reviewed: String,
    /// Only ever `false`: the publisher ships the rule without a test, so it never fails.
    active: Option<bool>,
}

pub struct Pack {
    entries: BTreeMap<String, Entry>,
    terms: BTreeMap<String, Vec<String>>,
}

fn text(value: &str, limit: usize) -> bool {
    !value.is_empty()
        && value.len() <= limit
        && value.trim() == value
        && value.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
}

/// `YYYY-MM-DD`, a day that exists.
pub(crate) fn iso_date(value: &str) -> bool {
    let shape = value.len() == 10
        && value.bytes().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        });
    let part = |range: std::ops::Range<usize>| value.get(range).and_then(|s| s.parse::<u32>().ok());
    let (true, Some(year), Some(month), Some(day)) = (shape, part(0..4), part(5..7), part(8..10))
    else {
        return false;
    };
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let last = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 28 + u32::from(leap),
        _ => return false,
    };
    (1..=last).contains(&day)
}

/// Upper case parts joined by '-', and at most one lower case letter as the last part
/// (`BR-DE-23-a`).
fn rule_id(value: &str) -> bool {
    let (base, suffix) = match value.rsplit_once('-') {
        Some((base, last)) if last.len() == 1 => (base, last),
        _ => (value, "A"),
    };
    suffix.bytes().all(|b| b.is_ascii_alphanumeric())
        && base.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        })
}

fn term(value: &str) -> bool {
    matches!(value.as_bytes(), [b'B', b'T' | b'G', b'-', b'1'..=b'9', rest @ ..] if rest.iter().all(u8::is_ascii_digit))
}

fn file<T: serde::de::DeserializeOwned>(
    raw: &str,
    p: &Profile,
) -> Result<BTreeMap<String, T>, &'static str> {
    let data: File<T> = toml::from_str(raw).map_err(|_| "invalid TOML or fields")?;
    if data.schema != 1 || data.profile != p.id || data.version != p.version || data.rule.is_empty()
    {
        return Err("invalid rule metadata");
    }
    Ok(data.rule)
}

impl Pack {
    pub fn parse(
        p: &Profile,
        set: &RuleSet,
        explanations: &str,
        map: &str,
    ) -> Result<Self, &'static str> {
        let entries = file::<Entry>(explanations, p)?;
        let terms = file::<Vec<String>>(map, p)?;
        if entries.keys().ne(terms.keys()) {
            return Err("rule keys differ");
        }
        for (id, e) in &entries {
            if !rule_id(id) {
                return Err("invalid rule ID");
            }
            if !set.stylesheets.contains(&e.stylesheet)
                || !text(&e.title, 80)
                || !text(&e.why, 200)
                || !text(&e.fix, 200)
                || !iso_date(&e.reviewed)
                || e.active == Some(true)
            {
                return Err("invalid explanation");
            }
        }
        for list in terms.values() {
            let mut seen = BTreeSet::new();
            if !list.iter().all(|t| term(t) && seen.insert(t)) {
                return Err("invalid or repeated business term");
            }
        }
        Ok(Self { entries, terms })
    }

    pub fn get(&self, id: &str) -> Option<(&Entry, &[String])> {
        Some((self.entries.get(id)?, self.terms.get(id)?))
    }
}

/// The explanations shipped for one rule set of `p`. A profile without valid files is a build error that
/// the tests catch; it never degrades to a partly explained report.
pub fn explanations(p: &Profile, set: &RuleSet) -> &'static Pack {
    let shipped = PACKS
        .iter()
        .find(|e| e.explanations.0 == set.explanations && e.bt_map.0 == set.bt_map);
    match shipped {
        Some(e) => e.pack.get_or_init(|| {
            Pack::parse(p, set, e.explanations.1, e.bt_map.1)
                .unwrap_or_else(|_| panic!("invalid embedded explanations"))
        }),
        None => panic!("no embedded explanations"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue;

    const HEADER: &str = "schema=1\nprofile='peppol'\nversion='3.0.22'\n";
    const EX: &str = "[rule.BR-06]\nstylesheet='CEN-EN16931-UBL'\ntitle='Title'\nwhy='Why'\nfix='Fix'\nreviewed='2026-12-15'\n";
    const BT: &str = "[rule]\nBR-06=['BT-27','BG-6']\n";
    fn valid(a: &str, b: &str) -> bool {
        let p = catalogue().unwrap().profile.remove(0);
        Pack::parse(&p, &p.rule_set[0], a, b).is_ok()
    }
    #[test]
    fn shipped_and_boundaries() {
        let all = catalogue().unwrap().profile;
        let count = |(p, s)| explanations(p, s).entries.len();
        let sets = all
            .iter()
            .flat_map(|p| p.rule_set.iter().map(move |s| (p, s)));
        assert_eq!(
            sets.map(count).collect::<Vec<_>>(),
            [420, 548, 348, 401, 281, 335]
        );
        let pack = explanations(&all[0], &all[0].rule_set[0]);
        assert_eq!(
            pack.get("BR-CO-15").unwrap().1,
            ["BT-112", "BT-109", "BT-110"]
        );
        assert!(pack.get("PEPPOL-EN16931-R008").unwrap().1.is_empty());
        assert!(pack.get("UNKNOWN").is_none());
        let a = format!("{HEADER}{EX}");
        let b = format!("{HEADER}{BT}");
        assert!(valid(&a, &b));
        for (field, max) in [("Title", 80), ("Why", 200), ("Fix", 200)] {
            assert!(valid(&a.replace(field, &"x".repeat(max)), &b));
            assert!(!valid(&a.replace(field, &"x".repeat(max + 1)), &b));
            for bad in ["", " x", "x ", "é", "x\ty"] {
                assert!(!valid(&a.replace(field, bad), &b));
            }
            assert!(!valid(
                &a.replace(&format!("'{field}'"), "'''two\nlines'''"),
                &b
            ));
        }
    }

    #[test]
    fn reject_headers_keys_and_duplicates() {
        let a = format!("{HEADER}{EX}");
        let b = format!("{HEADER}{BT}");
        for (old, new) in [
            ("schema=1", "schema=2"),
            ("peppol", "other"),
            ("3.0.22", "3.0.23"),
            ("schema=", "extra=1\nschema="),
            ("version='3.0.22'", ""),
        ] {
            assert!(!valid(&a.replace(old, new), &b));
            assert!(!valid(&a, &b.replace(old, new)));
        }
        assert!(!valid(&format!("{a}{EX}"), &b));
        assert!(!valid(&a, &format!("{b}BR-06=[]")));
        assert!(!valid(&a, &b.replace("06", "07")));
        assert!(!valid(&a.replace("BR", "br"), &b.replace("BR", "br")));
    }
    #[derive(Deserialize)]
    struct Contract {
        explanations: String,
        bt_map: String,
        case: Vec<Case>,
    }
    #[derive(Deserialize)]
    struct Case {
        what: String,
        r#in: String,
        old: String,
        new: String,
    }
    /// The web pages run the same cases (web/tests/unit.test.ts).
    #[test]
    fn the_cases_shared_with_the_pages() {
        let c: Contract = toml::from_str(include_str!("../contract-cases.toml")).unwrap();
        assert!(valid(&c.explanations, &c.bt_map) && c.case.len() > 20);
        for case in &c.case {
            let change = |text: &str, name| {
                if case.r#in != name && case.r#in != "both" {
                    return text.to_owned();
                }
                assert!(text.contains(&case.old), "{}", case.what);
                text.replace(&case.old, &case.new)
            };
            let a = change(&c.explanations, "explanations");
            let b = change(&c.bt_map, "bt_map");
            assert!(!valid(&a, &b), "{}", case.what);
        }
    }

    #[test]
    fn rules_without_a_test() {
        let a = format!("{HEADER}{EX}");
        let b = format!("{HEADER}{BT}");
        assert!(valid(&format!("{a}active=false"), &b));
        assert!(!valid(&format!("{a}active=true"), &b));
        let mut counts = vec![];
        for p in catalogue().unwrap().profile {
            for s in &p.rule_set {
                let entries = explanations(&p, s).entries.values();
                counts.push(entries.filter(|e| e.active.is_some()).count());
            }
        }
        assert_eq!(counts, [4, 4, 4, 6, 4, 6]);
    }

    #[test]
    fn rule_ids() {
        for good in [
            "BR-06",
            "BR-DE-23-a",
            "BR-DE-CVD-06-b",
            "PEPPOL-EN16931-R001",
            "BR-B-1",
        ] {
            assert!(rule_id(good), "{good}");
        }
        for bad in [
            "", "-", "br-06", "BR--06", "BR-06-", "BR-06-ab", "BR-a-06", "BR 06", "a",
        ] {
            assert!(!rule_id(bad), "{bad}");
        }
    }
    #[test]
    fn reject_fields_and_terms() {
        let a = format!("{HEADER}{EX}");
        let b = format!("{HEADER}{BT}");
        for line in EX.lines().skip(1) {
            assert!(!valid(&a.replace(line, ""), &b));
        }
        assert!(!valid(&format!("{a}unknown=1"), &b));
        assert!(!valid(&a.replace("CEN-EN16931-UBL", "other"), &b));
        for date in [
            "",
            "2026-2-10",
            "2026/12/10",
            "YYYY-MM-DD",
            "2026-00-10",
            "2026-02-29",
        ] {
            assert!(!valid(&a.replace("2026-12-15", date), &b));
        }
        for bad in [
            "BT-0", "BG-01", "BG-6", "bt-1", "BT-", "BG--1", "BX-1", "BT-1a", "BT-1 ",
        ] {
            assert!(!valid(&a, &b.replace("BT-27", bad)));
        }
    }
}
