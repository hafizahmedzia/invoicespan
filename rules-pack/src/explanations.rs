use super::{Profile, catalogue};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};

const TEXT: &str = include_str!("../explanations/peppol-3.0.22.toml");
const MAP: &str = include_str!("../bt-map/peppol-3.0.22.toml");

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

fn reviewed(value: &str) -> bool {
    value.len() == 10
        && value.bytes().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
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
    pub fn parse(p: &Profile, explanations: &str, map: &str) -> Result<Self, &'static str> {
        let entries = file::<Entry>(explanations, p)?;
        let terms = file::<Vec<String>>(map, p)?;
        if entries.keys().ne(terms.keys()) {
            return Err("rule keys differ");
        }
        for (id, e) in &entries {
            if !id.split('-').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
            }) {
                return Err("invalid rule ID");
            }
            if !matches!(
                e.stylesheet.as_str(),
                "CEN-EN16931-UBL" | "PEPPOL-EN16931-UBL"
            ) || !text(&e.title, 80)
                || !text(&e.why, 200)
                || !text(&e.fix, 200)
                || !reviewed(&e.reviewed)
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

fn embedded() -> Result<Pack, &'static str> {
    let data = catalogue().map_err(|_| "bad catalogue")?;
    let profile = data
        .profile
        .iter()
        .find(|p| p.id == "peppol" && p.default)
        .ok_or("missing profile")?;
    if profile.explanations != "explanations/peppol-3.0.22.toml"
        || profile.bt_map != "bt-map/peppol-3.0.22.toml"
    {
        return Err("unexpected embedded paths");
    }
    Pack::parse(profile, TEXT, MAP)
}

pub fn explanations() -> &'static Pack {
    static PACK: OnceLock<Pack> = OnceLock::new();
    PACK.get_or_init(|| match embedded() {
        Ok(pack) => pack,
        Err(_) => panic!("invalid embedded explanations"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "schema=1\nprofile='peppol'\nversion='3.0.22'\n";
    const EX: &str = "[rule.BR-06]\nstylesheet='CEN-EN16931-UBL'\ntitle='Title'\nwhy='Why'\nfix='Fix'\nreviewed='2026-12-15'\n";
    const BT: &str = "[rule]\nBR-06=['BT-27','BG-6']\n";
    fn valid(a: &str, b: &str) -> bool {
        let p = catalogue().unwrap().profile.remove(0);
        Pack::parse(&p, a, b).is_ok()
    }
    #[test]
    fn shipped_and_boundaries() {
        let pack = explanations();
        assert_eq!(pack.entries.len(), 22);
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
    #[test]
    fn reject_fields_and_terms() {
        let a = format!("{HEADER}{EX}");
        let b = format!("{HEADER}{BT}");
        for line in EX.lines().skip(1) {
            assert!(!valid(&a.replace(line, ""), &b));
        }
        assert!(!valid(&format!("{a}unknown=1"), &b));
        assert!(!valid(&a.replace("CEN-EN16931-UBL", "other"), &b));
        for date in ["", "2026-2-10", "2026/12/10", "YYYY-MM-DD"] {
            assert!(!valid(&a.replace("2026-12-15", date), &b));
        }
        for bad in [
            "BT-0", "BG-01", "BG-6", "bt-1", "BT-", "BG--1", "BX-1", "BT-1a", "BT-1 ",
        ] {
            assert!(!valid(&a, &b.replace("BT-27", bad)));
        }
    }
}
