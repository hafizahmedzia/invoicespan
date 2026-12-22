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
    pub(crate) fn mismatch_text(&self) -> String {
        let name = if self.id == "xrechnung" {
            "an XRechnung 3.0"
        } else {
            "a matching"
        };
        format!(
            "not {name} document: check the specification identifier, cbc:CustomizationID (BT-24)"
        )
    }
}

/// What decides the version when `--profile` names none.
#[derive(Clone, Debug)]
pub struct Choice {
    /// ISO date, UTC.
    pub today: String,
}
impl Choice {
    pub fn on(day: impl Into<String>) -> Self {
        Self { today: day.into() }
    }
    pub fn today() -> Self {
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        Self::on(iso_day(seconds / 86_400))
    }
}
/// The Gregorian date `days` after 1970-01-01.
fn iso_day(days: u64) -> String {
    let leap = |y: u64| y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    let (mut year, mut left) = (1970, days);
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
    let (found, selected_by) = match version {
        Some(v) => (
            data.profile.iter().find(|p| p.id == id && p.version == v),
            "ARGUMENT",
        ),
        None => (data.mandatory(id, &choice.today), "DATE"),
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
pub(crate) fn parts(spec: &str) -> (&str, Option<&str>) {
    spec.split_once('@')
        .map_or((spec, None), |(id, v)| (id, Some(v)))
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
pub struct Request<'a> {
    pub profile: Option<&'a str>,
    pub choice: Choice,
    pub rules_dir: Option<&'a Path>,
    pub disclosure: Disclosure,
}

/// R2 and R3 take precedence over R4. No cache or input access before R6.
pub fn run(request: &Request<'_>, inputs: &[Input]) -> RunReport {
    let spec = request.profile;
    let p = match load_profile(spec.unwrap_or_default(), &request.choice) {
        Ok(p) => p,
        Err(e) => return RunReport::stopped(ProfileInfo::requested(spec), e),
    };
    let fail = |e| RunReport::stopped(ProfileInfo::loaded(&p, None), e);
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
    match load_rules(&p, request.rules_dir) {
        Ok(r) => {
            let options = CheckOptions {
                show_values: request.disclosure == Disclosure::Allowed,
            };
            let mut report = check(&r, inputs, &options);
            report.notices = notices(&p, &request.choice);
            report
        }
        Err(e) => fail(e),
    }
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
            assert_eq!(iso_day(days), expected);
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
