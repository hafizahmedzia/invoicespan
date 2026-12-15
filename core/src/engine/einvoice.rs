//! Compiled only into the P0-01 smoke example.
use einvoice_validator::{
    CacheStatus, FetchOptions, FetchedRuleSet, RuleSetCache, SchemaId, Syntax, fetched_rule_set,
};
use std::path::{Path, PathBuf};

const PROFILE: &str = "peppol-bis-billing-ubl";

#[derive(Debug, thiserror::Error)]
pub enum SmokeError {
    #[error("engine failed: {0}")]
    Engine(#[from] einvoice_validator::Error),
    #[error("{0}")]
    Contract(&'static str),
}

fn pinned() -> Result<&'static FetchedRuleSet, SmokeError> {
    let rules = fetched_rule_set(PROFILE, Some(Syntax::Ubl))?
        .ok_or(SmokeError::Contract("Peppol UBL missing from catalogue"))?;
    if einvoice_validator::VERSION != "0.4.0" || rules.version() != "3.0.22" {
        return Err(SmokeError::Contract("unexpected engine or Peppol version"));
    }
    Ok(rules)
}

pub fn fetch(dir: &Path, sources: Option<PathBuf>) -> Result<(), SmokeError> {
    let cache = RuleSetCache::at(dir);
    let rules = pinned()?;
    if cache.status(rules) != CacheStatus::Missing {
        return Err(SmokeError::Contract("fetch requires a fresh cache"));
    }

    let mut options = FetchOptions::new();
    if let Some(path) = sources {
        options = options.from_dir(path);
    }
    cache.fetch(PROFILE, &options)?;
    if cache.status(rules) != CacheStatus::Cached {
        return Err(SmokeError::Contract("Peppol bundle was not verified"));
    }
    Ok(())
}

pub fn load(dir: &Path) -> Result<(), SmokeError> {
    let cache = RuleSetCache::at(dir);
    let rules = pinned()?;
    if cache.status(rules) != CacheStatus::Cached {
        return Err(SmokeError::Contract("no verified Peppol bundle"));
    }
    let validator = cache.load_rule_set(rules)?;
    let actual = validator.rule_set();
    let expected = einvoice_validator::RuleSet::parse(rules.manifest())?;
    if actual.name() != PROFILE
        || actual.version() != rules.version()
        || actual.schema() != Some(&SchemaId::Ubl21)
        || actual.unchecked_schema().is_some()
        || actual.stylesheets().len() != 2
        || !actual
            .stylesheets()
            .iter()
            .zip(expected.stylesheets())
            .all(|(a, b)| {
                a.name() == b.name() && a.version() == b.version() && a.sha256() == b.sha256()
            })
        || expected.stylesheets().len() != 2
    {
        return Err(SmokeError::Contract("unexpected UBL schema or stylesheets"));
    }
    Ok(())
}
