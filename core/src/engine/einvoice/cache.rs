//! The verified packages on this machine: which one a profile needs, fetching and listing.
use super::*;
use einvoice_validator::{CacheStatus, FetchedRuleSet, RuleSetCache};

pub(super) fn cache(dir: Option<&Path>) -> Result<RuleSetCache, Problem> {
    if let Some(d) = dir {
        return Ok(RuleSetCache::at(d));
    }
    RuleSetCache::new().map_err(|_| {
        Problem::new(
            "RULES_MISSING",
            "rules cache folder could not be determined; set ISPAN_RULES_DIR",
        )
    })
}
/// The pinned packages of a profile, one for each of its rule sets.
pub(super) fn pins(p: &Profile) -> Result<Vec<&'static FetchedRuleSet>, Problem> {
    if p.engine_version != ev::VERSION || p.engine != info().name {
        return Err(mismatch());
    }
    let find = |s: &RuleSet| {
        let set = ev::fetched_rule_set(&s.engine_rule_set, None)
            .ok()
            .flatten()
            .ok_or_else(|| missing(p))?;
        if !s.part && set.version() != p.version {
            return Err(mismatch());
        }
        Ok(set)
    };
    p.rule_set.iter().map(find).collect()
}
/// The first one that is not ready decides.
pub(super) fn status(c: &RuleSetCache, pins: &[&FetchedRuleSet]) -> CacheStatus {
    pins.iter()
        .map(|set| c.status(set))
        .find(|s| *s != CacheStatus::Cached)
        .unwrap_or(CacheStatus::Cached)
}
/// The stylesheets of one rule set, as its pinned manifest has them.
pub(super) fn sheets(p: &Profile, s: &RuleSet, m: &ev::RuleSet) -> Result<Vec<Sheet>, Problem> {
    let found: Vec<_> = m
        .stylesheets()
        .iter()
        .filter(|e| !s.part || s.stylesheets.iter().any(|name| name == e.name()))
        .collect();
    if !found
        .iter()
        .map(|e| e.name())
        .eq(s.stylesheets.iter().map(String::as_str))
        || m.schema().map(ev::SchemaId::as_str) != Some(s.schema.as_str())
        || !(s.part || scenarios_agree(s, m))
    {
        return Err(corrupt(p));
    }
    if s.part && found.iter().any(|e| e.version() != p.version) {
        return Err(mismatch());
    }
    Ok(found
        .into_iter()
        .map(|e| Sheet {
            name: e.name().into(),
            version: e.version().into(),
            sha256: e.sha256().into(),
        })
        .collect())
}
/// All rule sets of the profile together. Two of them may come from one package.
pub(super) fn details(p: &Profile, pins: &[&FetchedRuleSet]) -> Result<RulesInfo, Problem> {
    let mut all = RulesInfo {
        release: p.version.clone(),
        sources: vec![],
        stylesheets: vec![],
    };
    for (s, set) in p.rule_set.iter().zip(pins) {
        let m = ev::RuleSet::parse(set.manifest()).map_err(|_| corrupt(p))?;
        all.stylesheets.extend(sheets(p, s, &m)?);
        if set.sources().is_empty() {
            return Err(corrupt(p));
        }
        for s in set.sources() {
            let source = Source {
                what: s.what().into(),
                file: s.file().into(),
                algorithm: s.algorithm().into(),
                digest: s.digest().into(),
            };
            if !all.sources.contains(&source) {
                all.sources.push(source);
            }
        }
    }
    Ok(all)
}

/// Every scenario the profile accepts exists in the package and runs all its stylesheets.
fn scenarios_agree(p: &RuleSet, m: &ev::RuleSet) -> bool {
    m.selects_by_scenario() != p.scenarios.is_empty()
        && p.scenarios.iter().all(|name| {
            m.scenarios().iter().any(|s| {
                s.name() == name
                    && s.stylesheets()
                        .is_some_and(|sheets| sheets == p.stylesheets.as_slice())
            })
        })
}

// The 0.4.0 fetcher flattens HTTP, digests and some disk errors into Fetch.
// Never pass a substring from the diagnostic (possibly a user path) to the CLI.
fn classify_fetch(error: ev::Error, from: Option<&Path>) -> FetchCause {
    match error {
        ev::Error::Checksum { .. } => FetchCause::Hash,
        ev::Error::Io { path, .. } if from.is_some_and(|dir| path.parent() == Some(dir)) => {
            FetchCause::Source
        }
        ev::Error::Io { .. } => FetchCause::Cache,
        ev::Error::Fetch { message } => {
            if message.ends_with("(pinned): refused") {
                return FetchCause::Hash;
            }
            if message.starts_with("cannot write the download of ") || message.contains(".part: ") {
                return FetchCause::Cache;
            }
            if let Some(url) = message.strip_prefix("https://") {
                let host = [
                    "github.com",
                    "codeload.github.com",
                    "repo1.maven.org",
                    "projekte.kosit.org",
                ]
                .into_iter()
                .find(|h| Some(*h) == url.split('/').next());
                let status = message
                    .split_once(": HTTP ")
                    .and_then(|(_, s)| s.split_whitespace().next())
                    .and_then(|n| n.parse::<u16>().ok())
                    .filter(|n| (100..600).contains(n));
                return FetchCause::Network { host, status };
            }
            FetchCause::Source
        }
        _ => FetchCause::Source,
    }
}

pub fn fetch_rules(
    profile: &Profile,
    dir: Option<&Path>,
    from: Option<&Path>,
) -> Result<RulesInfo, RunError> {
    let failed = |cause| {
        let mut problem = Problem::new("FETCH_FAILED", "could not install verified rules");
        problem.fetch_cause = Some(cause);
        problem
    };
    let c = cache(dir).map_err(|_| failed(FetchCause::Cache))?;
    let pins = pins(profile)?;
    for (set, pin) in profile.rule_set.iter().zip(&pins) {
        // Rule sets of one package arrive together.
        if c.status(pin) == CacheStatus::Cached {
            continue;
        }
        let mut opts = ev::FetchOptions::new();
        if let Some(path) = from {
            opts = opts.from_dir(path)
        }
        c.fetch(&set.engine_rule_set, &opts)
            .map_err(|e| failed(classify_fetch(e, from)))?;
        if c.status(pin) != CacheStatus::Cached {
            return Err(failed(FetchCause::Cache));
        }
    }
    details(profile, &pins)
}
/// Where the packages and the choice of `ispan rules use` live.
pub(crate) fn cache_dir(dir: Option<&Path>) -> Result<std::path::PathBuf, Problem> {
    Ok(cache(dir)?.root().to_path_buf())
}
pub(crate) fn is_ready(p: &Profile, dir: Option<&Path>) -> bool {
    cache(dir).is_ok_and(|c| pins(p).is_ok_and(|pins| status(&c, &pins) == CacheStatus::Cached))
}
pub fn list_rules(dir: Option<&Path>, today: &str) -> RulesList {
    let mut choice = Choice::on(today);
    match crate::selection::read(dir) {
        Ok(selected) => choice.selected = selected,
        Err(e) => {
            // The rows stay: they show what the choice could be. None of them is chosen.
            let mut result = list(cache(dir), &choice);
            result.profiles.iter_mut().for_each(|r| r.selected = false);
            result.run_error = Some(e);
            return result;
        }
    }
    list(cache(dir), &choice)
}
fn list(cache: Result<RuleSetCache, Problem>, choice: &Choice) -> RulesList {
    let mut result = RulesList {
        schema_version: SCHEMA_VERSION,
        tool: tool(),
        cache_dir: None,
        selection: vec![],
        profiles: vec![],
        run_error: None,
    };
    let (c, cat) = match cache.and_then(|c| Ok((c, catalogue()?))) {
        Ok(x) => x,
        Err(e) => {
            result.run_error = Some(e);
            return result;
        }
    };
    result.cache_dir = Some(c.root().to_string_lossy().into_owned());
    result.selection = choice
        .selected
        .iter()
        .map(|(id, version)| Selected {
            id: id.clone(),
            version: version.clone(),
        })
        .collect();
    for data in cat.profile.clone() {
        let selected = load_profile(&data.id, choice).is_ok_and(|s| s.version == data.version);
        let p = Profile {
            data,
            selected_by: "ARGUMENT",
        };
        let pins = pins(&p).ok();
        let status = pins.as_ref().map(|pins| status(&c, pins));
        let rules = pins
            .filter(|_| matches!(status, Some(CacheStatus::Cached)))
            .and_then(|pins| details(&p, &pins).ok());
        let (status, reason) = if rules.is_some() {
            ("READY", None)
        } else if matches!(status, Some(CacheStatus::Missing)) {
            (
                "MISSING",
                Some(format!("not fetched; run: ispan rules fetch {}", p.spec())),
            )
        } else {
            (
                "INVALID",
                Some(format!(
                    "rules cache is damaged; run: ispan rules fetch {}",
                    p.spec()
                )),
            )
        };
        result.profiles.push(Row {
            id: p.data.id,
            version: p.data.version,
            status,
            selected,
            mandatory_from: p.data.mandatory_from,
            rules,
            reason,
        });
    }
    result
        .profiles
        .extend(cat.unsupported.into_iter().map(|p| Row {
            id: p.id,
            version: p.version,
            status: "UNSUPPORTED",
            selected: false,
            mandatory_from: None,
            reason: Some(p.reason),
            rules: None,
        }));
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fetch_diagnostics_are_not_echoed() {
        for (message, expected) in [
            (
                "https://github.com/XX00TEST: HTTP 503 (5 attempts)",
                "network (HTTP 503 from github.com)",
            ),
            (
                "https://codeload.github.com/XX00TEST (from https://github.com/a): HTTP 403",
                "network (HTTP 403 from codeload.github.com)",
            ),
            ("https://XX00TEST.example/private: TLS: XX00TEST", "network"),
            (
                "https://repo1.maven.org/X: cannot connect to XX00TEST",
                "network (repo1.maven.org)",
            ),
            (
                "https://github.com/a has SHA-256 x, expected y (pinned): refused",
                "hash",
            ),
            (
                "cannot write the download of https://github.com/a: XX00TEST",
                "cache",
            ),
            ("XX00TEST: bad archive", "source"),
        ] {
            let cause = classify_fetch(
                ev::Error::Fetch {
                    message: message.into(),
                },
                None,
            );
            assert_eq!(cause.to_string(), expected);
        }
        let err = ev::Error::Io {
            path: "XX00TEST/archive".into(),
            source: std::io::ErrorKind::PermissionDenied.into(),
        };
        assert_eq!(
            classify_fetch(err, Some(Path::new("XX00TEST"))),
            FetchCause::Source
        );
    }
}
