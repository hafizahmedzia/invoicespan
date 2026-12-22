//! Offline invoice validation. Only fetch_rules may access the network.
mod compare;
mod engine;
mod explain;
mod input;
mod location;
mod mask;
mod profile;
mod render;
mod report;
mod selection;
mod support;
mod verdict;
pub use engine::{Rules, Update, fetch_rules, list_rules, load_rules, update_rules};
pub use input::{CheckOptions, Input, check};
pub use profile::*;
pub use render::*;
pub use report::*;
pub use selection::{Used, use_rules};
pub use support::*;
pub use verdict::*;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RULES_VERSION: &str = invoicespan_rules::VERSION;

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Versions {
        workspace: String,
        rust: String,
        edition: String,
        engine: Engine,
    }

    #[derive(Deserialize)]
    struct Engine {
        version: String,
        default_features: bool,
        features: Vec<String>,
    }

    fn locked() -> Versions {
        serde_json::from_str(include_str!("../../versions.lock.json")).unwrap()
    }

    #[test]
    fn workspace_versions_agree() {
        let lock = locked();
        assert_eq!(VERSION, lock.workspace);
        assert_eq!(RULES_VERSION, VERSION);
        assert_eq!(env!("CARGO_PKG_RUST_VERSION"), lock.rust);
        assert_eq!(lock.edition, "2024");
    }

    #[test]
    fn only_fetch_is_approved() {
        let engine = locked().engine;
        assert_eq!(engine.version, "0.4.0");
        assert!(!engine.default_features);
        assert_eq!(engine.features, ["fetch"]);
    }
}
