//! Local metadata only. The engine owns the rule hashes.
mod explanations;
pub use explanations::{Entry, Pack, explanations};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Catalogue {
    pub schema: u32,
    pub profile: Vec<Profile>,
    pub unsupported: Vec<Unsupported>,
}
#[derive(Deserialize, Clone, Debug)]
pub struct Profile {
    pub id: String,
    pub version: String,
    pub default: bool,
    pub engine: String,
    pub engine_version: String,
    pub engine_rule_set: String,
    pub documents: Vec<String>,
    pub mandatory_from: String,
    pub explanations: String,
    pub bt_map: String,
}
#[derive(Deserialize)]
pub struct Unsupported {
    pub id: String,
    pub version: String,
    pub reason: String,
}
pub fn catalogue() -> Result<Catalogue, toml::de::Error> {
    toml::from_str(include_str!("../profiles.toml"))
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use serde::Deserialize;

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
