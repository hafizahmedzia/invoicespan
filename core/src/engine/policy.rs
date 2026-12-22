//! What a profile makes of an engine report. Knows no engine type.
use crate::Profile;

/// The engine's own three levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Level {
    Fatal,
    Warning,
    Other,
}

/// The severity we report. `Other` is information only when the rule says so, or when the
/// matched scenario gives the rule that level. Anything unknown is fatal, never a pass.
pub(super) fn severity(level: Level, flag: Option<&str>, from_scenario: bool) -> &'static str {
    match level {
        Level::Fatal => "FATAL",
        Level::Warning => "WARNING",
        Level::Other if from_scenario || flag == Some("information") => "INFO",
        Level::Other => "FATAL",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Selection {
    /// The rules of this profile ran.
    Applies,
    /// The document does not belong to this profile (V1-C).
    WrongProfile,
    /// The engine selected in a way this profile does not know: nothing counts as run.
    Unknown,
}

/// `scenario`: the one that matched; `rejected`: the engine found none.
pub(super) fn selection(profile: &Profile, scenario: Option<&str>, rejected: bool) -> Selection {
    let expected = &profile.scenarios;
    match scenario {
        None if expected.is_empty() && !rejected => Selection::Applies,
        _ if expected.is_empty() => Selection::Unknown,
        _ if rejected => Selection::WrongProfile,
        Some(name) if expected.iter().any(|s| s == name) => Selection::Applies,
        Some(_) => Selection::WrongProfile,
        None => Selection::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;

    #[test]
    fn unknown_levels_are_fatal() {
        for (level, flag, scenario, expected) in [
            (Level::Fatal, Some("information"), false, "FATAL"),
            (Level::Warning, Some("fatal"), true, "WARNING"),
            (Level::Other, Some("information"), false, "INFO"),
            (Level::Other, Some("fatal"), true, "INFO"),
            (Level::Other, None, false, "FATAL"),
            (Level::Other, Some("info"), false, "FATAL"),
            (Level::Other, Some(""), false, "FATAL"),
        ] {
            assert_eq!(severity(level, flag, scenario), expected);
        }
    }

    #[test]
    fn only_the_profiles_own_scenarios_apply() {
        let mut p = load_profile("peppol", &Choice::on("2026-12-22")).unwrap();
        assert_eq!(selection(&p, None, false), Selection::Applies);
        assert_eq!(selection(&p, None, true), Selection::Unknown);
        assert_eq!(selection(&p, Some("X"), false), Selection::Unknown);
        p.data.scenarios = vec!["X".into()];
        assert_eq!(selection(&p, Some("X"), false), Selection::Applies);
        assert_eq!(selection(&p, Some("Y"), false), Selection::WrongProfile);
        assert_eq!(selection(&p, None, true), Selection::WrongProfile);
        assert_eq!(selection(&p, None, false), Selection::Unknown);
    }
}
