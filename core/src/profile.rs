use crate::*;
use std::path::Path;

/// One supported version of a profile, and why this run uses it.
#[derive(Clone, Debug)]
pub struct Profile {
    pub(crate) data: invoicespan_rules::Profile,
    pub(crate) selected_by: &'static str,
}
impl std::ops::Deref for Profile {
    type Target = invoicespan_rules::Profile;
    fn deref(&self) -> &Self::Target {
        &self.data
    }
}
impl Profile {
    /// `id@version`: always names this version, whatever the date.
    pub fn spec(&self) -> String {
        format!("{}@{}", self.id, self.version)
    }
    /// Names the field to look at, never its value.
    pub(crate) fn mismatch_text(&self, schema: &str) -> String {
        let name = if self.id == "xrechnung" {
            "an XRechnung 3.0"
        } else {
            "a matching"
        };
        let field = if schema == "cii-d16b" {
            "ram:GuidelineSpecifiedDocumentContextParameter/ram:ID"
        } else {
            "cbc:CustomizationID"
        };
        format!("not {name} document: check the specification identifier, {field} (BT-24)")
    }
}

/// What decides the version when `--profile` names none.
#[derive(Clone, Debug, Default)]
pub struct Choice {
    /// ISO date, UTC.
    pub today: String,
    /// Profile id -> version, from `ispan rules use`. Comes before the date.
    pub(crate) selected: std::collections::BTreeMap<String, String>,
}
impl Choice {
    pub fn on(day: impl Into<String>) -> Self {
        Self {
            today: day.into(),
            ..Self::default()
        }
    }
    pub fn today() -> Self {
        Self::on(today())
    }
}
/// Today's date in UTC, as the clock of this machine has it.
pub fn today() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    iso_day(now)
}
/// The Gregorian date (UTC) `seconds` after 1970-01-01T00:00Z.
fn iso_day(seconds: u64) -> String {
    let leap = |y: u64| y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    let (mut year, mut left) = (1970, seconds / 86_400);
    while left >= 365 + u64::from(leap(year)) {
        left -= 365 + u64::from(leap(year));
        year += 1;
    }
    let mut month = 1;
    for length in [
        31,
        28 + u64::from(leap(year)),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
    ] {
        if left < length {
            break;
        }
        left -= length;
        month += 1;
    }
    format!("{year:04}-{month:02}-{:02}", left + 1)
}

pub(crate) fn catalogue() -> Result<invoicespan_rules::Catalogue, RunError> {
    invoicespan_rules::catalogue().map_err(|_| mismatch())
}
pub fn load_profile(spec: &str, choice: &Choice) -> Result<Profile, RunError> {
    let (id, version) = parts(spec);
    let data = catalogue()?;
    let exact = |v: &str| data.profile.iter().find(|p| p.id == id && p.version == v);
    let (found, selected_by) = match (version, choice.selected.get(id)) {
        (Some(v), _) => (exact(v), "ARGUMENT"),
        (None, Some(v)) => {
            let found = exact(v).ok_or_else(|| {
                let text =
                    format!("\"ispan rules use\" chose a {id} version that is not supported");
                Problem::new("RULES_SELECTION", text)
            })?;
            (Some(found), "RULES_USE")
        }
        (None, None) => (data.mandatory(id, &choice.today), "DATE"),
    };
    if let Some(p) = found {
        return Ok(Profile {
            data: p.clone(),
            selected_by,
        });
    }
    if let Some(p) = data
        .unsupported
        .iter()
        .find(|p| p.id == id && (p.version == "*" || version == Some(p.version.as_str())))
    {
        return Err(Problem::new("NOT_SUPPORTED", &p.reason));
    }
    let mut known: Vec<String> = vec![];
    for p in &data.profile {
        for name in [p.id.clone(), format!("{}@{}", p.id, p.version)] {
            if !known.contains(&name) {
                known.push(name);
            }
        }
    }
    Err(Problem::new(
        "BAD_ARGUMENT",
        format!("select a supported --profile: {}", known.join(", ")),
    ))
}
/// Like [`load_profile`], with the choice of `ispan rules use`. A mistake in `spec` comes
/// first, and a written version does not read the file.
pub fn resolve_profile(
    spec: &str,
    today: &str,
    dir: Option<&Path>,
) -> Result<(Profile, Choice), RunError> {
    let mut choice = Choice::on(today);
    let plain = load_profile(spec, &choice)?;
    if parts(spec).1.is_some() {
        return Ok((plain, choice));
    }
    choice.selected = crate::selection::read(dir)?;
    Ok((load_profile(spec, &choice)?, choice))
}
pub(crate) fn parts(spec: &str) -> (&str, Option<&str>) {
    spec.split_once('@')
        .map_or((spec, None), |(id, v)| (id, Some(v)))
}

/// The version that `--compare` names. It must be later than the one the run uses.
fn load_compared(base: &Profile, version: &str, choice: &Choice) -> Result<Profile, RunError> {
    let refuse = |text: String| Problem::new("BAD_ARGUMENT", text);
    let profile = if version == "next" {
        let data = catalogue()?;
        let since = base.mandatory_from.as_deref().unwrap_or_default();
        let next = data
            .next(&base.id, since.max(&choice.today))
            .ok_or_else(|| {
                refuse(format!(
                    "{} has no version that becomes mandatory after today",
                    base.id
                ))
            })?;
        load_profile(&format!("{}@{}", next.id, next.version), choice)?
    } else {
        load_profile(&format!("{}@{version}", base.id), choice)?
    };
    if profile.mandatory_from <= base.mandatory_from {
        return Err(refuse(format!(
            "--compare needs a version later than {} {}",
            base.id, base.version
        )));
    }
    Ok(profile)
}

/// Advice about the whole run. Never changes a verdict or the exit code (BR-15).
fn notices(profile: &Profile, choice: &Choice) -> Vec<Notice> {
    let Ok(data) = catalogue() else {
        return vec![];
    };
    data.mandatory(&profile.id, &choice.today)
        .filter(|m| m.mandatory_from > profile.mandatory_from)
        .map(|m| Notice {
            code: "RULES_OUTDATED",
            message: format!(
                "{} {} is mandatory since {}; this run used {}",
                m.id,
                m.version,
                m.mandatory_from.as_deref().unwrap_or_default(),
                profile.version
            ),
        })
        .into_iter()
        .collect()
}

/// CLI decision passed to the pipeline. A denied request must not be silently masked.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Disclosure {
    #[default]
    Masked,
    Denied,
    Allowed,
}

/// One `ispan check`.
#[derive(Default)]
pub struct Request<'a> {
    pub profile: Option<&'a str>,
    /// A version of the same profile, or `next`.
    pub compare: Option<&'a str>,
    pub fail_on_next: bool,
    /// ISO date, UTC. Decides the version when nothing else does.
    pub today: String,
    pub rules_dir: Option<&'a Path>,
    pub disclosure: Disclosure,
}

/// R2, R2a and R3 take precedence over R4. No cache or input access before R6.
pub fn run(request: &Request<'_>, inputs: &[Input]) -> RunReport {
    let spec = request.profile;
    let (p, choice) =
        match resolve_profile(spec.unwrap_or_default(), &request.today, request.rules_dir) {
            Ok(found) => found,
            Err(e) => return RunReport::stopped(ProfileInfo::requested(spec), e),
        };
    let mut next = None;
    let refused = match (request.compare, request.fail_on_next) {
        (None, true) => Some(Problem::new(
            "BAD_ARGUMENT",
            "--fail-on-next needs --compare",
        )),
        (None, false) => None,
        (Some(version), _) => match load_compared(&p, version, &choice) {
            Ok(found) => {
                next = Some(found);
                None
            }
            Err(e) => Some(e),
        },
    };
    let fail = |e| {
        let mut report = RunReport::stopped(ProfileInfo::loaded(&p, None), e);
        report.compare = next.as_ref().map(|n| {
            let mut info = CompareInfo::new(n, request.fail_on_next, None);
            info.summary.exit_code = report.summary.exit_code;
            info
        });
        report
    };
    if let Some(e) = refused {
        return fail(e);
    }
    if request.disclosure == Disclosure::Denied {
        return fail(Problem::new(
            "SHOW_VALUES_NOT_ALLOWED",
            "--show-values requires two terminal streams and CI unset",
        ));
    }
    if inputs
        .iter()
        .filter(|i| matches!(i, Input::Stdin | Input::BufferedStdin(_)))
        .count()
        > 1
    {
        return fail(Problem::new("BAD_ARGUMENT", "stdin may be used only once"));
    }
    let load = |p: &Profile| load_rules(p, request.rules_dir);
    let (rules, compared) =
        match load(&p).and_then(|r| Ok((r, next.as_ref().map(load).transpose()?))) {
            Ok(loaded) => loaded,
            Err(e) => return fail(e),
        };
    let options = CheckOptions {
        show_values: request.disclosure == Disclosure::Allowed,
        compare: compared.as_ref(),
        fail_on_next: request.fail_on_next,
    };
    let mut report = check(&rules, inputs, &options);
    report.notices = notices(&p, &choice);
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar() {
        for (days, expected) in [
            (0, "1970-01-01"),
            (58, "1970-02-28"),
            (59, "1970-03-01"),
            (789, "1972-02-29"),
            (11_016, "2000-02-29"),
            (20_809, "2026-12-22"),
            (20_818, "2026-12-31"),
            (20_819, "2027-01-01"),
            (20_870, "2027-02-21"),
            (20_871, "2027-02-22"),
            (47_540, "2100-02-28"),
            (47_541, "2100-03-01"),
        ] {
            assert_eq!(iso_day(days * 86_400), expected);
            assert_eq!(iso_day(days * 86_400 + 86_399), expected);
        }
    }

    #[test]
    fn the_default_and_the_notice_follow_the_calendar() {
        // 2027-02-21T23:59:59Z and one second later.
        for (seconds, version) in [(1_803_254_399, "3.0.22"), (1_803_254_400, "3.1.0")] {
            let choice = Choice::on(iso_day(seconds));
            let default = load_profile("peppol", &choice).unwrap();
            assert_eq!(
                (default.version.as_str(), default.selected_by),
                (version, "DATE")
            );
            assert_eq!(notices(&default, &choice), []);
            let next = load_profile("peppol@3.1.0", &choice).unwrap();
            assert_eq!(notices(&next, &choice), []);
            let old = load_profile("peppol@3.0.22", &choice).unwrap();
            let expected = (version == "3.1.0").then(|| Notice {
                code: "RULES_OUTDATED",
                message: "peppol 3.1.0 is mandatory since 2027-02-22; this run used 3.0.22".into(),
            });
            assert_eq!(notices(&old, &choice), Vec::from_iter(expected));
            let xr = load_profile("xrechnung", &choice).unwrap();
            assert_eq!(
                (xr.version.as_str(), notices(&xr, &choice)),
                ("3.0.2", vec![])
            );
        }
    }

    #[test]
    fn compare_needs_a_later_version() {
        let run = |profile, compare, day: &str, fail_on_next| {
            let request = Request {
                profile: Some(profile),
                compare,
                fail_on_next,
                today: day.into(),
                rules_dir: Some(Path::new("not-a-cache")),
                ..Request::default()
            };
            let r = run(&request, &[]);
            let e = r.run_error.unwrap();
            assert_eq!(r.summary.exit_code, e.exit());
            assert!(r.documents.is_empty());
            (e.code, r.compare.map(|c| c.version))
        };
        let (day, late) = ("2026-12-22", "2027-02-22");
        let found = ("RULES_MISSING", Some("3.1.0".to_owned()));
        assert_eq!(run("peppol", Some("next"), day, false), found);
        assert_eq!(run("peppol", Some("3.1.0"), day, true), found);
        // The date has passed, but naming the version still works.
        assert_eq!(run("peppol@3.0.22", Some("3.1.0"), late, false), found);
        for (profile, compare, day, fail_on_next) in [
            ("peppol", None, day, true),
            ("peppol", Some("3.0.22"), day, false),
            ("peppol", Some("9.9"), day, false),
            ("peppol", Some(""), day, false),
            ("peppol@3.1.0", Some("3.0.22"), day, false),
            ("peppol@3.1.0", Some("3.1.0"), day, false),
            ("peppol@3.1.0", Some("next"), day, false),
            ("peppol@3.0.22", Some("next"), late, false),
            ("peppol", Some("next"), late, false),
            ("xrechnung", Some("next"), day, false),
            ("xrechnung", Some("3.0.2"), day, false),
        ] {
            assert_eq!(
                run(profile, compare, day, fail_on_next),
                ("BAD_ARGUMENT", None)
            );
        }
    }

    #[test]
    fn an_exact_version_ignores_the_date() {
        for day in ["1970-01-01", "2026-12-22", "2099-01-01"] {
            let p = load_profile("peppol@3.0.22", &Choice::on(day)).unwrap();
            assert_eq!(
                (p.spec().as_str(), p.selected_by),
                ("peppol@3.0.22", "ARGUMENT")
            );
            assert_eq!(
                load_profile("peppol", &Choice::on(day))
                    .unwrap()
                    .selected_by,
                "DATE"
            );
        }
    }
}
