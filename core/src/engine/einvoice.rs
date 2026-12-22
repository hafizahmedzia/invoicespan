use super::policy::{Level, Selection, selection, severity};
use super::*;
use einvoice_validator::{
    self as ev, CacheStatus, FetchedRuleSet, RuleSetCache, Syntax, ValidateOptions,
};
pub(super) struct Adapter {
    profile: Profile,
    validator: ev::Validator,
    pack: RulesInfo,
}
pub(crate) fn info() -> Info {
    Info {
        name: "einvoice-validator",
        version: ev::VERSION,
    }
}
fn cache(dir: Option<&Path>) -> Result<RuleSetCache, Problem> {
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
fn pin(p: &Profile) -> Result<&'static FetchedRuleSet, Problem> {
    let set = ev::fetched_rule_set(&p.engine_rule_set, Some(Syntax::Ubl))
        .map_err(|_| missing(p))?
        .ok_or_else(|| missing(p))?;
    if set.version() != p.version || p.engine_version != ev::VERSION || p.engine != info().name {
        return Err(mismatch());
    }
    Ok(set)
}
fn details(p: &Profile, set: &FetchedRuleSet) -> Result<RulesInfo, Problem> {
    let m = ev::RuleSet::parse(set.manifest()).map_err(|_| corrupt(p))?;
    if set.sources().is_empty()
        || !m
            .stylesheets()
            .iter()
            .map(|s| s.name())
            .eq(p.stylesheets.iter().map(String::as_str))
        || m.schema() != Some(&ev::SchemaId::Ubl21)
        || !scenarios_agree(p, &m)
    {
        return Err(corrupt(p));
    }
    Ok(RulesInfo {
        release: set.version().into(),
        sources: set
            .sources()
            .iter()
            .map(|s| Source {
                what: s.what().into(),
                file: s.file().into(),
                algorithm: s.algorithm().into(),
                digest: s.digest().into(),
            })
            .collect(),
        stylesheets: m
            .stylesheets()
            .iter()
            .map(|s| Sheet {
                name: s.name().into(),
                version: s.version().into(),
                sha256: s.sha256().into(),
            })
            .collect(),
    })
}

/// Every scenario the profile accepts exists in the rule set and runs all its stylesheets.
fn scenarios_agree(p: &Profile, m: &ev::RuleSet) -> bool {
    m.selects_by_scenario() != p.scenarios.is_empty()
        && p.scenarios.iter().all(|name| {
            m.scenarios().iter().any(|s| {
                s.name() == name
                    && s.stylesheets()
                        .is_some_and(|sheets| sheets == p.stylesheets.as_slice())
            })
        })
}

pub fn load_rules(profile: &Profile, dir: Option<&Path>) -> Result<Rules, RunError> {
    let c = cache(dir)?;
    let set = pin(profile)?;
    match c.status(set) {
        CacheStatus::Missing => return Err(missing(profile)),
        CacheStatus::Cached => {}
        _ => return Err(corrupt(profile)),
    }
    let validator = c.load_rule_set(set).map_err(|_| corrupt(profile))?;
    let pack = details(profile, set)?;
    let actual = validator.rule_set();
    if actual.name() != profile.engine_rule_set
        || actual.version() != profile.version
        || actual.schema() != Some(&ev::SchemaId::Ubl21)
        || actual.stylesheets().len() != pack.stylesheets.len()
        || !actual
            .stylesheets()
            .iter()
            .zip(&pack.stylesheets)
            .all(|(s, p)| s.name() == p.name && s.version() == p.version && s.sha256() == p.sha256)
    {
        return Err(corrupt(profile));
    }
    Ok(Rules {
        profile: profile.clone(),
        adapter: Box::new(Adapter {
            profile: profile.clone(),
            validator,
            pack,
        }),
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
    let set = pin(profile)?;
    if c.status(set) != CacheStatus::Cached {
        let mut opts = ev::FetchOptions::new();
        if let Some(path) = from {
            opts = opts.from_dir(path)
        }
        c.fetch(&profile.engine_rule_set, &opts)
            .map_err(|e| failed(classify_fetch(e, from)))?;
        if c.status(set) != CacheStatus::Cached {
            return Err(failed(FetchCause::Cache));
        }
    }
    details(profile, set)
}
/// Where the packs and the choice of `ispan rules use` live.
pub(crate) fn cache_dir(dir: Option<&Path>) -> Result<std::path::PathBuf, Problem> {
    Ok(cache(dir)?.root().to_path_buf())
}
pub(crate) fn is_ready(p: &Profile, dir: Option<&Path>) -> bool {
    cache(dir).is_ok_and(|c| pin(p).is_ok_and(|set| c.status(set) == CacheStatus::Cached))
}
pub fn list_rules(dir: Option<&Path>, today: &str) -> RulesList {
    let mut choice = Choice::on(today);
    match crate::selection::read(dir) {
        Ok(selected) => choice.selected = selected,
        Err(e) => return list(Err(e), &choice),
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
        let set = pin(&p).ok();
        let status = set.map(|s| c.status(s));
        let rules = set
            .filter(|_| matches!(status, Some(CacheStatus::Cached)))
            .and_then(|s| details(&p, s).ok());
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
fn map_error(err: ev::Error) -> EngineError {
    match err {
        ev::Error::NotXml { .. } => EngineError::NotXml,
        ev::Error::Limit {
            limit: ev::LimitExceeded::Depth { .. },
            ..
        } => EngineError::TooDeep,
        _ => EngineError::Failed,
    }
}
const SCHEMA: &str = "ubl-2.1";
fn element(s: &str) -> String {
    let Some((ns, local)) = s.split_once('}') else {
        return s.into();
    };
    match ns.trim_start_matches('{') {
        "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2" => {
            format!("cbc:{local}")
        }
        "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2" => {
            format!("cac:{local}")
        }
        _ => local.to_owned(),
    }
}
impl ValidationEngine for Adapter {
    fn info(&self) -> Info {
        info()
    }
    fn rules(&self) -> &RulesInfo {
        &self.pack
    }
    fn validate(&self, xml: &[u8]) -> Result<EngineOutput, EngineError> {
        let options = ValidateOptions::new().fail_closed(self.profile.fail_closed);
        let report = self
            .validator
            .validate_with(xml, &options)
            .map_err(map_error)?;
        self.adapt(report)
    }
}
impl Adapter {
    fn adapt(&self, report: ev::Report) -> Result<EngineOutput, EngineError> {
        let manifest = self.validator.rule_set();
        let applies = match selection(
            &self.profile,
            report.scenario.as_deref(),
            report.no_scenario.is_some(),
        ) {
            Selection::Applies => true,
            Selection::Unknown => false,
            Selection::WrongProfile => return Err(EngineError::WrongProfile),
        };
        let scenario = manifest
            .scenarios()
            .iter()
            .find(|s| Some(s.name()) == report.scenario.as_deref());
        let checked = manifest.schema() == Some(&ev::SchemaId::Ubl21)
            && manifest.unchecked_schema().is_none();
        let mut checks = vec![CheckRun {
            name: SCHEMA.into(),
            kind: "SCHEMA",
            sha256: None,
            status: if checked {
                CheckStatus::Ran
            } else {
                CheckStatus::NotRun
            },
        }];
        let mut findings = Vec::new();
        for error in &report.schema_errors {
            let name = element(&error.element);
            findings.push(Finding {
                source: "SCHEMA",
                severity: "FATAL",
                stylesheet: SCHEMA.into(),
                rule_id: None,
                location: (!name.is_empty()).then(|| name.clone()),
                line: Some(error.line),
                column: Some(error.column),
                bt: vec![],
                message: format!("Schema error ({}) in element {name}", error.kind),
                explanation: None,
            });
        }
        for expected in &self.pack.stylesheets {
            let actual = report
                .stylesheets
                .iter()
                .find(|s| s.name == expected.name)
                .filter(|_| applies);
            let status = match actual {
                None => CheckStatus::NotRun,
                Some(s) if s.failure.is_some() => CheckStatus::Failed,
                Some(_) => CheckStatus::Ran,
            };
            checks.push(CheckRun {
                name: expected.name.clone(),
                kind: "STYLESHEET",
                sha256: actual.map(|s| s.sha256.clone()),
                status,
            });
            if let Some(s) = actual {
                for f in &s.findings {
                    let level = match f.severity {
                        ev::Severity::Fatal => Level::Fatal,
                        ev::Severity::Warning => Level::Warning,
                        ev::Severity::Other => Level::Other,
                    };
                    let given =
                        f.id.as_deref()
                            .and_then(|id| scenario.and_then(|s| s.level(id)))
                            .is_some();
                    findings.push(Finding {
                        source: "SCHEMATRON",
                        rule_id: f.id.clone(),
                        severity: severity(level, f.flag.as_deref(), given),
                        stylesheet: s.name.clone(),
                        location: (!f.location.is_empty()).then(|| f.location.clone()),
                        line: None,
                        column: None,
                        bt: vec![],
                        message: f.text.clone(),
                        explanation: None,
                    });
                }
            }
        }
        #[cfg(test)]
        if checks.iter().all(|c| c.status == CheckStatus::Ran) {
            assert_eq!(
                report.verdict() == ev::Verdict::Valid,
                !findings.iter().any(|f| f.severity == "FATAL")
            );
        }
        Ok(EngineOutput {
            scenario: report.scenario,
            checks,
            findings,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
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
    fn peppol() -> Profile {
        load_profile("peppol@3.0.22", &Choice::on("2026-12-22")).unwrap()
    }
    enum Fault {
        Internal,
        NotXml,
        Depth,
        Missing,
        NoId,
    }
    struct Stub {
        fault: Fault,
        pack: RulesInfo,
    }
    impl ValidationEngine for Stub {
        fn info(&self) -> Info {
            info()
        }
        fn rules(&self) -> &RulesInfo {
            &self.pack
        }
        fn validate(&self, _: &[u8]) -> Result<EngineOutput, EngineError> {
            let message = "XX00TEST_PRIVATE".to_owned();
            let mut checks = vec![CheckRun {
                name: SCHEMA.into(),
                kind: "SCHEMA",
                sha256: None,
                status: CheckStatus::Ran,
            }];
            checks.extend(self.pack.stylesheets.iter().map(|s| CheckRun {
                name: s.name.clone(),
                kind: "STYLESHEET",
                sha256: Some(s.sha256.clone()),
                status: CheckStatus::Ran,
            }));
            match self.fault {
                Fault::Internal => Err(map_error(ev::Error::Internal { message })),
                Fault::NotXml => Err(map_error(ev::Error::NotXml {
                    line: 1,
                    column: 2,
                    message,
                })),
                Fault::Depth => Err(map_error(ev::Error::Limit {
                    limit: ev::LimitExceeded::Depth {
                        max: 256,
                        line: 1,
                        column: 2,
                    },
                    message,
                })),
                Fault::Missing => {
                    checks[2].status = CheckStatus::NotRun;
                    checks[2].sha256 = None;
                    Ok(EngineOutput {
                        scenario: None,
                        checks,
                        findings: vec![],
                    })
                }
                Fault::NoId => Ok(EngineOutput {
                    scenario: None,
                    checks,
                    findings: vec![Finding {
                        source: "SCHEMATRON",
                        rule_id: None,
                        severity: "FATAL",
                        stylesheet: self.pack.stylesheets[0].name.clone(),
                        location: Some(String::new()),
                        line: None,
                        column: None,
                        bt: vec![],
                        message: "XX00TEST_PRIVATE and Long Name, A AB ABC".into(),
                        explanation: None,
                    }],
                }),
            }
        }
    }
    fn report(fault: Fault) -> RunReport {
        let profile = peppol();
        let pack = details(&profile, pin(&profile).unwrap()).unwrap();
        let rules = Rules {
            profile,
            adapter: Box::new(Stub { fault, pack }),
        };
        let input=Input::BufferedStdin(br#"<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"><EndpointID>XX00TEST_PRIVATE</EndpointID><PartyName><Name>Long  Name</Name></PartyName><Address><Line>A</Line><CityName>AB</CityName></Address></Invoice>"#.to_vec());
        check(&rules, &[input], &CheckOptions::default())
    }
    fn golden(r: &RunReport, file: &str) {
        let mut json: Value = serde_json::from_str(&render_json(r)).unwrap();
        json["tool"]["version"] = "<version>".into();
        assert_eq!(json, serde_json::from_str::<Value>(file).unwrap());
        assert!(!render_text(r, false).contains("XX00TEST"));
    }
    #[test]
    fn d6_internal() {
        let r = report(Fault::Internal);
        golden(
            &r,
            include_str!("../../../cli/tests/golden/d6-internal.json"),
        );
        assert!(render_text(&r, false).contains("engine failed (ENGINE_FAILED)"));
    }
    #[test]
    fn d6_not_xml() {
        let r = report(Fault::NotXml);
        golden(
            &r,
            include_str!("../../../cli/tests/golden/d6-not-xml.json"),
        );
    }
    #[test]
    fn d6_depth() {
        let r = report(Fault::Depth);
        golden(&r, include_str!("../../../cli/tests/golden/d6-depth.json"));
    }
    #[test]
    fn d7_missing_report() {
        let r = report(Fault::Missing);
        golden(
            &r,
            include_str!("../../../cli/tests/golden/d7-not-run.json"),
        );
        assert!(render_text(&r, false).contains("not run: PEPPOL-EN16931-UBL"));
    }
    #[test]
    fn absent_id_empty_location_and_masking() {
        let r = report(Fault::NoId);
        golden(&r, include_str!("../../../cli/tests/golden/no-id.json"));
        assert!(render_text(&r, false).contains("(no rule id)"));
    }
    #[test]
    fn catalogue_and_version_guard() {
        let p = peppol();
        let set = pin(&p).unwrap();
        assert_eq!(set.version(), p.version);
        assert_eq!(ev::VERSION, p.engine_version);
        for field in ["engine", "release"] {
            let mut changed = p.clone();
            if field == "engine" {
                changed.data.engine_version = "0.0.0".into()
            } else {
                changed.data.version = "3.0.0".into()
            }
            let Err(e) = load_rules(&changed, Some(Path::new("not-a-cache"))) else {
                panic!("wrong version accepted")
            };
            golden(
                &RunReport::stopped(ProfileInfo::loaded(&p, None), e),
                include_str!("../../../cli/tests/golden/r6-mismatch.json"),
            );
        }
    }
    #[test]
    #[ignore = "needs verified cache in conformance job"]
    fn compare_engine_and_our_verdict() {
        let cache = std::env::var_os("ISPAN_RULES_DIR").unwrap();
        let r = load_rules(&peppol(), Some(Path::new(&cache))).unwrap();
        let xml = include_str!("../../tests/fixtures/example.xml");
        for (s, v) in [
            (xml.to_owned(), Verdict::Pass),
            (
                xml.replace("12.00</cbc:PayableAmount>", "13.00</cbc:PayableAmount>"),
                Verdict::Fail,
            ),
            (
                xml.replace("<Invoice ", "<Invoice bad='bad' "),
                Verdict::Fail,
            ),
            (xml.replace("10.00", "XX00TEST"), Verdict::Incomplete),
        ] {
            let report = check(
                &r,
                &[Input::BufferedStdin(s.into_bytes())],
                &CheckOptions::default(),
            );
            assert_eq!(report.documents[0].verdict, v);
        }
    }
    #[test]
    #[ignore = "requires official R001 and the verified cache"]
    fn missing_stylesheet_cannot_pass_even_when_engine_says_complete() {
        let root = std::env::var_os("ISPAN_CONFORMANCE_DIR").unwrap();
        let text = std::fs::read_to_string(
            Path::new(&root).join("unit-UBL-PEPPOL/PEPPOL-EN16931-R001.xml"),
        )
        .unwrap();
        let doc = roxmltree::Document::parse(&text).unwrap();
        let case = doc
            .descendants()
            .find(|n| {
                n.tag_name().name() == "test"
                    && n.descendants().any(|a| {
                        a.tag_name().name() == "success" && a.text() == Some("PEPPOL-EN16931-R001")
                    })
            })
            .unwrap();
        let invoice = case
            .children()
            .find(|n| n.tag_name().name() == "Invoice")
            .unwrap();
        let p = peppol();
        let r = pin(&p).unwrap();
        let cache = RuleSetCache::at(std::env::var_os("ISPAN_RULES_DIR").unwrap());
        let adapter = Adapter {
            validator: cache.load_rule_set(r).unwrap(),
            pack: details(&p, r).unwrap(),
            profile: p.clone(),
        };
        let mut raw = adapter
            .validator
            .validate_with(
                &text.as_bytes()[invoice.range()],
                &ValidateOptions::new().fail_closed(true),
            )
            .unwrap();
        assert_eq!(raw.stylesheets.pop().unwrap().name, "PEPPOL-EN16931-UBL");
        assert!(raw.is_complete());
        let Ok(result) = adapter.adapt(raw) else {
            panic!("no result")
        };
        assert_eq!(result.checks[2].status, CheckStatus::NotRun);
        assert_eq!(result.checks[2].sha256, None);
    }
}
