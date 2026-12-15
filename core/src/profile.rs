use crate::*;
pub use invoicespan_rules::Profile;
pub(crate) fn catalogue() -> Result<invoicespan_rules::Catalogue, RunError> {
    invoicespan_rules::catalogue().map_err(|_| mismatch())
}
pub fn load_profile(spec: &str) -> Result<Profile, RunError> {
    let (id, version) = parts(spec);
    let data = catalogue()?;
    if let Some(p) = data
        .profile
        .into_iter()
        .find(|p| p.id == id && version.map_or(p.default, |v| p.version == v))
    {
        return Ok(p);
    }
    if let Some(p) = data
        .unsupported
        .iter()
        .find(|p| p.id == id && (p.version == "*" || version == Some(p.version.as_str())))
    {
        return Err(Problem::new("NOT_SUPPORTED", &p.reason));
    }
    Err(Problem::new(
        "BAD_ARGUMENT",
        "select --profile peppol or peppol@3.0.22",
    ))
}
pub(crate) fn parts(spec: &str) -> (&str, Option<&str>) {
    spec.split_once('@')
        .map_or((spec, None), |(id, v)| (id, Some(v)))
}

/// Run-level ordering: R2, R3, R5, R6, then input expansion. No file is opened before R7.
pub fn run_check(spec: Option<&str>, inputs: &[Input], dir: Option<&std::path::Path>) -> RunReport {
    let p = match load_profile(spec.unwrap_or_default()) {
        Ok(p) => p,
        Err(e) => return RunReport::stopped(ProfileInfo::requested(spec), e),
    };
    let fail = |e| RunReport::stopped(ProfileInfo::loaded(&p, None), e);
    if inputs
        .iter()
        .filter(|i| matches!(i, Input::Stdin | Input::BufferedStdin(_)))
        .count()
        > 1
    {
        return fail(Problem::new("BAD_ARGUMENT", "stdin may be used only once"));
    }
    match load_rules(&p, dir) {
        Ok(r) => check(&r, inputs, &CheckOptions {}),
        Err(e) => fail(e),
    }
}
