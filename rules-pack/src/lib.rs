//! Workspace identity for the rules crate. No official artefacts are bundled.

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
