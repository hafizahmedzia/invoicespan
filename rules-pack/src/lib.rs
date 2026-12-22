//! Local metadata only. The engine owns the rule hashes.
mod explanations;
pub use explanations::{Entry, Pack, explanations};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalogue {
    pub schema: u32,
    pub profile: Vec<Profile>,
    pub unsupported: Vec<Unsupported>,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub id: String,
    pub version: String,
    pub engine: String,
    pub engine_version: String,
    /// ISO date (UTC). Required when the id has more than one version.
    pub mandatory_from: Option<String>,
    /// One for each syntax; no document type is in two of them.
    pub rule_set: Vec<RuleSet>,
}
/// The rules of a profile for the document types of one syntax.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct RuleSet {
    /// The engine's name for the package.
    pub engine_rule_set: String,
    pub documents: Vec<String>,
    /// The engine's name for the XML Schema that runs first.
    pub schema: String,
    /// Every stylesheet that must run, in order.
    pub stylesheets: Vec<String>,
    /// Only `stylesheets` of the package, whatever scenario a document matches. Their own
    /// version is then the version of the profile.
    #[serde(default)]
    pub part: bool,
    /// Whether the engine itself must treat an unknown severity as fatal.
    pub fail_closed: bool,
    /// The scenarios that belong to this profile; empty when it has none.
    #[serde(default)]
    pub scenarios: Vec<String>,
    pub explanations: String,
    pub bt_map: String,
}
impl Profile {
    fn since(&self) -> &str {
        self.mandatory_from.as_deref().unwrap_or_default()
    }
    /// The rules for a document type, or `None` when this profile does not support it.
    pub fn rules_for(&self, document: &str) -> Option<usize> {
        self.rule_set
            .iter()
            .position(|s| s.documents.iter().any(|d| d == document))
    }
    fn complete(&self) -> bool {
        let documents: Vec<_> = self.rule_set.iter().flat_map(|s| &s.documents).collect();
        !documents.is_empty()
            && documents
                .iter()
                .enumerate()
                .all(|(i, d)| !documents[..i].contains(d))
            && self.rule_set.iter().all(|s| {
                !s.documents.is_empty()
                    && !s.stylesheets.is_empty()
                    && !(s.part && !s.scenarios.is_empty())
            })
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unsupported {
    pub id: String,
    pub version: String,
    pub reason: String,
}
impl Catalogue {
    fn versions(&self, id: &str) -> std::vec::IntoIter<&Profile> {
        let mut found: Vec<_> = self.profile.iter().filter(|p| p.id == id).collect();
        found.sort_by_key(|p| p.since());
        found.into_iter()
    }
    /// The version of `id` that is mandatory on `today`. Before the first one, the first.
    pub fn mandatory(&self, id: &str, today: &str) -> Option<&Profile> {
        self.versions(id)
            .rfind(|p| p.since() <= today)
            .or_else(|| self.versions(id).next())
    }
    /// The version of `id` that becomes mandatory next after `since`.
    pub fn next(&self, id: &str, since: &str) -> Option<&Profile> {
        self.versions(id).find(|p| p.since() > since)
    }
    fn consistent(&self) -> bool {
        self.schema == 3
            && self.profile.iter().all(|p| {
                let versions = self.versions(&p.id).count();
                let same = self
                    .versions(&p.id)
                    .filter(|q| q.version == p.version || (versions > 1 && q.since() == p.since()));
                same.count() == 1
                    && p.mandatory_from
                        .as_deref()
                        .map_or(versions == 1, explanations::iso_date)
                    && p.complete()
            })
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    schema: u32,
    selected: std::collections::BTreeMap<String, String>,
}
/// Profile id -> version, as `ispan rules use` writes them.
pub fn selection(raw: &str) -> Result<std::collections::BTreeMap<String, String>, &'static str> {
    toml::from_str::<Selection>(raw)
        .ok()
        .filter(|s| s.schema == 1)
        .map(|s| s.selected)
        .ok_or("invalid selection")
}
pub fn catalogue() -> Result<Catalogue, &'static str> {
    parse(include_str!("../profiles.toml"))
}
fn parse(raw: &str) -> Result<Catalogue, &'static str> {
    toml::from_str::<Catalogue>(raw)
        .ok()
        .filter(Catalogue::consistent)
        .ok_or("invalid profile catalogue")
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::{catalogue, parse};
    use serde::Deserialize;

    const TWO: &str = "schema = 3\nunsupported = []\n[[profile]]\nid='a'\nversion='1'\nmandatory_from='2026-01-01'\nREST\n[[profile]]\nid='a'\nversion='2'\nmandatory_from='2027-02-22'\nREST\n[[profile]]\nid='b'\nversion='1'\nREST";
    fn text() -> String {
        TWO.replace(
            "REST",
            "engine='e'\nengine_version='1'\n[[profile.rule_set]]\nengine_rule_set='r'\ndocuments=['D']\nschema='s'\nstylesheets=['S']\nfail_closed=true\nexplanations='x'\nbt_map='y'",
        )
    }

    #[test]
    fn the_calendar_decides_the_mandatory_version() {
        let c = parse(&text()).unwrap();
        let on = |id, day| c.mandatory(id, day).map(|p| p.version.as_str());
        assert_eq!(on("a", "2027-02-21"), Some("1"));
        assert_eq!(on("a", "2027-02-22"), Some("2"));
        assert_eq!(on("a", "2099-01-01"), Some("2"));
        // A clock set before the first date still gets a real version.
        assert_eq!(on("a", "1970-01-01"), Some("1"));
        assert_eq!(on("b", "1970-01-01"), Some("1"));
        assert_eq!(on("c", "2027-01-01"), None);
        assert_eq!(c.next("a", "2026-12-22").unwrap().version, "2");
        assert!(c.next("a", "2027-02-22").is_none());
        assert!(c.next("b", "2026-12-22").is_none());
    }

    #[test]
    fn rejects_an_ambiguous_calendar() {
        assert!(catalogue().is_ok() && parse(&text()).is_ok());
        for (old, new) in [
            ("schema = 3", "schema = 2"),
            ("mandatory_from='2027-02-22'\n", ""),
            ("2027-02-22", "2026-01-01"),
            ("2027-02-22", "22-02-2027"),
            ("version='2'", "version='1'"),
            ("stylesheets=['S']", "stylesheets=[]"),
            ("documents=['D']", "documents=[]"),
            ("documents=['D']", "documents=['D','E','D']"),
            ("fail_closed=true", "fail_closed=true\nextra=1"),
            (
                "fail_closed=true",
                "fail_closed=true\npart=true\nscenarios=['X']",
            ),
        ] {
            assert!(parse(&text().replace(old, new)).is_err(), "{old} -> {new}");
        }
    }

    #[test]
    fn the_document_type_selects_the_rules() {
        let c = parse(&text()).unwrap();
        assert_eq!(c.profile[0].rules_for("D"), Some(0));
        assert_eq!(c.profile[0].rules_for("E"), None);
        let second = "\n[[profile.rule_set]]\nengine_rule_set='r'\ndocuments=['E']\nschema='s'\nstylesheets=['S']\nfail_closed=true\nexplanations='x'\nbt_map='y'";
        let c = parse(&(text() + second)).unwrap();
        assert_eq!(c.profile[2].rules_for("E"), Some(1));
        assert!(parse(&(text() + &second.replace("'E'", "'D'"))).is_err());
        assert!(parse(text().split("[[profile.rule_set]]").next().unwrap()).is_err());
    }

    #[derive(Deserialize)]
    struct Manifest {
        dependencies: std::collections::BTreeMap<String, toml::Value>,
    }

    #[test]
    fn rules_remain_a_data_only_crate() {
        let manifest: Manifest = toml::from_str(include_str!("../Cargo.toml")).unwrap();
        let deps: Vec<_> = manifest.dependencies.keys().map(String::as_str).collect();
        assert_eq!(deps, ["serde", "toml"]);
    }
}
