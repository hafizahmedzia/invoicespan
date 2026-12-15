//! InvoiceSpan workspace identity. No invoice API is available at this stage.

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
