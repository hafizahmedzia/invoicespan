use super::policy::{Level, Selection, selection, severity};
use super::*;
use einvoice_validator::{self as ev, CacheStatus, FetchedRuleSet, RuleSetCache, ValidateOptions};
use invoicespan_rules::RuleSet;
mod cache;
pub(crate) use cache::{cache_dir, is_ready};
pub use cache::{fetch_rules, list_rules};

/// The engine with one rule set of a profile.
struct Adapter {
    set: RuleSet,
    validator: ev::Validator,
    sheets: Vec<Sheet>,
}
pub(crate) fn info() -> Info {
    Info {
        name: "einvoice-validator",
        version: ev::VERSION,
    }
}

pub fn load_rules(profile: &Profile, dir: Option<&Path>) -> Result<Rules, RunError> {
    let c = cache::cache(dir)?;
    let pins = cache::pins(profile)?;
    match cache::status(&c, &pins) {
        CacheStatus::Missing => return Err(missing(profile)),
        CacheStatus::Cached => {}
        _ => return Err(corrupt(profile)),
    }
    let info = cache::details(profile, &pins)?;
    let engines = profile
        .rule_set
        .iter()
        .zip(pins)
        .map(|(s, pin)| load(profile, s, &c, pin).map(|a| Box::new(a) as Box<dyn ValidationEngine>))
        .collect::<Result<_, _>>()?;
    Ok(Rules {
        profile: profile.clone(),
        info,
        engines,
    })
}
fn load(
    p: &Profile,
    s: &RuleSet,
    c: &RuleSetCache,
    pin: &FetchedRuleSet,
) -> Result<Adapter, Problem> {
    let whole = ev::RuleSet::parse(pin.manifest()).map_err(|_| corrupt(p))?;
    let sheets = cache::sheets(p, s, &whole)?;
    let validator = if s.part {
        load_part(p, s, &whole, &c.bundle_dir(pin))
    } else {
        c.load_rule_set(pin).ok()
    };
    let validator = validator.ok_or_else(|| corrupt(p))?;
    let actual = validator.rule_set();
    if actual.name() != s.engine_rule_set
        || actual.version() != p.version
        || actual.schema().map(ev::SchemaId::as_str) != Some(s.schema.as_str())
        || actual.selects_by_scenario() == s.scenarios.is_empty()
        || !actual
            .stylesheets()
            .iter()
            .map(|e| (e.name(), e.version(), e.sha256()))
            .eq(sheets.iter().map(|e| (&*e.name, &*e.version, &*e.sha256)))
    {
        return Err(corrupt(p));
    }
    Ok(Adapter {
        set: s.clone(),
        validator,
        sheets,
    })
}
/// Only the stylesheets the profile names, by a manifest of our own. Paths and hashes are
/// those of the pinned one, and the engine checks each file against its hash.
fn load_part(p: &Profile, s: &RuleSet, whole: &ev::RuleSet, dir: &Path) -> Option<ev::Validator> {
    let mut manifest = format!(
        "format = 1\nname = \"{0}\"\ntitle = \"{0}\"\nversion = \"{1}\"\nschema = \"{2}\"\n",
        s.engine_rule_set, p.version, s.schema
    );
    let mut files = vec![];
    for name in &s.stylesheets {
        let e = whole.stylesheets().iter().find(|e| e.name() == name)?;
        manifest += &format!(
            "\n[[stylesheet]]\nname = \"{name}\"\npath = \"{}\"\nsha256 = \"{}\"\nversion = \"{}\"\n",
            e.path(),
            e.sha256(),
            e.version()
        );
        files.push((e.path(), std::fs::read(dir.join(e.path())).ok()?));
    }
    let files: Vec<_> = files.iter().map(|(p, bytes)| (*p, &bytes[..])).collect();
    ev::Validator::from_bundle(&manifest, &files).ok()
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
impl ValidationEngine for Adapter {
    fn validate(&self, xml: &[u8]) -> Result<EngineOutput, EngineError> {
        let options = ValidateOptions::new().fail_closed(self.set.fail_closed);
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
            &self.set.scenarios,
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
        let checked = manifest.schema().is_some() && manifest.unchecked_schema().is_none();
        let mut checks = vec![CheckRun {
            name: self.set.schema.clone(),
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
            let name = crate::location::element(&error.element);
            findings.push(Finding {
                source: "SCHEMA",
                severity: "FATAL",
                stylesheet: self.set.schema.clone(),
                rule_id: None,
                location: (!name.is_empty()).then(|| name.clone()),
                line: Some(error.line),
                column: Some(error.column),
                bt: vec![],
                message: format!("Schema error ({}) in element {name}", error.kind),
                explanation: None,
            });
        }
        for expected in &self.sheets {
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
        fn validate(&self, _: &[u8]) -> Result<EngineOutput, EngineError> {
            let message = "XX00TEST_PRIVATE".to_owned();
            let mut checks = vec![CheckRun {
                name: "ubl-2.1".into(),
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
        let info = cache::details(&profile, &cache::pins(&profile).unwrap()).unwrap();
        let pack = info.clone();
        let rules = Rules {
            profile,
            info,
            engines: vec![Box::new(Stub { fault, pack })],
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
        assert_eq!(cache::pins(&p).unwrap()[0].version(), p.version);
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
        let cache = RuleSetCache::at(std::env::var_os("ISPAN_RULES_DIR").unwrap());
        let pin = cache::pins(&p).unwrap()[0];
        let Ok(adapter) = load(&p, &p.rule_set[0], &cache, pin) else {
            panic!("not loaded")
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
