//! Element names and positions, never a value. An element or attribute that the invoice
//! schemas do not have can carry a name somebody made up, so it is shown as `*`.
use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

/// Every name of the schemas, by prefix; `-` for the document elements of UBL and `@` for
/// attributes. Written by scripts/v1_names.py.
static NAMES: LazyLock<HashMap<&str, HashSet<&str>>> = LazyLock::new(|| {
    include_str!("names.txt")
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(prefix, names)| (prefix, names.split(' ').collect()))
        .collect()
});

/// Whether the schemas have this name under this prefix (`cbc:`, or empty for a UBL root).
fn listed(prefix: &str, name: &str) -> bool {
    let key = match prefix.trim_end_matches(':') {
        "" => "-",
        prefix => prefix,
    };
    NAMES.get(key).is_some_and(|names| names.contains(name))
}

/// The usual prefix of an invoice namespace, UBL or CII. The document element of UBL has none.
fn prefix(namespace: &str) -> Option<&'static str> {
    Some(match namespace {
        "urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
        | "urn:oasis:names:specification:ubl:schema:xsd:CreditNote-2" => "",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2" => "cac:",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2" => "cbc:",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonExtensionComponents-2" => "ext:",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonSignatureComponents-2" => "sig:",
        "urn:oasis:names:specification:ubl:schema:xsd:SignatureAggregateComponents-2" => "sac:",
        "urn:oasis:names:specification:ubl:schema:xsd:SignatureBasicComponents-2" => "sbc:",
        "http://www.w3.org/2000/09/xmldsig#" => "ds:",
        "urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100" => "rsm:",
        "urn:un:unece:uncefact:data:standard:ReusableAggregateBusinessInformationEntity:100" => {
            "ram:"
        }
        "urn:un:unece:uncefact:data:standard:UnqualifiedDataType:100" => "udt:",
        "urn:un:unece:uncefact:data:standard:QualifiedDataType:100" => "qdt:",
        _ => return None,
    })
}

/// `cbc:ID` for `{namespace}ID`; only the local name in a namespace we do not know.
pub(crate) fn element(expanded: &str) -> String {
    let Some((namespace, local)) = expanded.split_once('}') else {
        return expanded.into();
    };
    let known = prefix(namespace.trim_start_matches('{')).unwrap_or_default();
    format!("{known}{local}")
}

/// One step of a path the engine writes: `Q{namespace}Name[1]` or
/// `*:Name[namespace-uri()='namespace'][1]`.
struct Step<'a> {
    braces: bool,
    namespace: &'a str,
    name: &'a str,
    position: usize,
}
impl Step<'_> {
    /// The prefix, when the schemas have this element.
    fn known(&self) -> Option<&'static str> {
        prefix(self.namespace).filter(|p| listed(p, self.name))
    }
}
/// The steps and the attribute at the end. `None` for anything that is not such a path.
fn steps(location: &str) -> Option<(Vec<Step<'_>>, Option<&str>)> {
    let (mut found, mut rest) = (vec![], location);
    while !rest.is_empty() {
        let step = rest.strip_prefix('/')?;
        if let Some(attribute) = step.strip_prefix('@') {
            return is_name(attribute).then_some((found, Some(attribute)));
        }
        let braces = step.starts_with("Q{");
        let (namespace, name, tail) = if let Some(step) = step.strip_prefix("Q{") {
            let (namespace, step) = step.split_once('}')?;
            let (name, tail) = step.split_at(step.find('[')?);
            (namespace, name, tail)
        } else {
            let (name, step) = step.strip_prefix("*:")?.split_once("[namespace-uri()='")?;
            let (namespace, tail) = step.split_once("']")?;
            (namespace, name, tail)
        };
        let (position, tail) = tail.strip_prefix('[')?.split_once(']')?;
        found.push(Step {
            braces,
            namespace,
            name,
            position: position.parse().ok()?,
        });
        rest = tail;
    }
    (!found.is_empty()).then_some((found, None))
}
fn attribute(name: &str) -> &str {
    if listed("@", name) { name } else { "*" }
}

/// The location of a finding as a short path: `/Invoice/cac:TaxTotal[1]`. An element that is
/// not in the schemas becomes `*`. `None` for anything that is not such a path.
pub(crate) fn short(location: &str) -> Option<String> {
    if location == "/" {
        return Some(location.into());
    }
    let (steps, last) = steps(location)?;
    let mut path = String::new();
    for (i, step) in steps.iter().enumerate() {
        path.push('/');
        match step.known() {
            Some(prefix) => path.extend([prefix, step.name]),
            None => path.push('*'),
        }
        if i > 0 {
            path.push_str(&format!("[{}]", step.position));
        }
    }
    if let Some(name) = last {
        path.extend(["/@", attribute(name)]);
    }
    Some(path)
}
/// The engine's own path without the names that are not in the schemas. Anything that is not
/// such a path stays as it is.
pub(crate) fn masked(location: String) -> String {
    let Some((steps, last)) = steps(&location) else {
        return location;
    };
    if steps.iter().all(|s| s.known().is_some()) && last.is_none_or(|a| listed("@", a)) {
        return location;
    }
    let mut path = String::new();
    for step in &steps {
        let (namespace, name) = match step.known() {
            Some(_) => (step.namespace, step.name),
            None => ("*", "*"),
        };
        path.push_str(&if step.braces {
            format!("/Q{{{namespace}}}{name}[{}]", step.position)
        } else {
            format!(
                "/*:{name}[namespace-uri()='{namespace}'][{}]",
                step.position
            )
        });
    }
    if let Some(name) = last {
        path.extend(["/@", attribute(name)]);
    }
    path
}
/// What [`element`] returned, or `*` when the schemas do not have the element.
pub(crate) fn known(element: &str) -> &str {
    let (prefix, name) = element.split_once(':').unwrap_or(("", element));
    if !matches!(prefix, "@" | "-") && listed(prefix, name) {
        element
    } else {
        "*"
    }
}
fn is_name(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;
    const UBL: &str = "urn:oasis:names:specification:ubl:schema:xsd:";

    #[test]
    fn both_notations_give_the_same_short_path() {
        let (invoice, cac) = (
            format!("{UBL}Invoice-2"),
            format!("{UBL}CommonAggregateComponents-2"),
        );
        for long in [
            format!(
                "/*:Invoice[namespace-uri()='{invoice}'][1]/*:TaxTotal[namespace-uri()='{cac}'][2]"
            ),
            format!("/Q{{{invoice}}}Invoice[1]/Q{{{cac}}}TaxTotal[2]"),
        ] {
            assert_eq!(short(&long).as_deref(), Some("/Invoice/cac:TaxTotal[2]"));
            assert_eq!(
                short(&format!("{long}/@mimeCode")).as_deref(),
                Some("/Invoice/cac:TaxTotal[2]/@mimeCode")
            );
        }
        assert_eq!(short("/").as_deref(), Some("/"));
    }

    #[test]
    fn cii_has_a_prefix_on_its_document_element_too() {
        let data = "urn:un:unece:uncefact:data:standard:";
        let long = format!(
            "/Q{{{data}CrossIndustryInvoice:100}}CrossIndustryInvoice[1]\
             /Q{{{data}ReusableAggregateBusinessInformationEntity:100}}IssueDateTime[1]\
             /Q{{{data}UnqualifiedDataType:100}}DateTimeString[1]"
        );
        assert_eq!(
            short(&long).as_deref(),
            Some("/rsm:CrossIndustryInvoice/ram:IssueDateTime[1]/udt:DateTimeString[1]")
        );
        for name in [
            "rsm:CrossIndustryInvoice",
            "ram:ID",
            "udt:DateTimeString",
            "qdt:DateTimeString",
        ] {
            assert_eq!(known(name), name);
        }
    }

    #[test]
    fn the_official_signature_names_are_shown() {
        for (namespace, name, expected) in [
            (
                format!("{UBL}CommonSignatureComponents-2"),
                "UBLDocumentSignatures",
                "sig:UBLDocumentSignatures",
            ),
            (
                format!("{UBL}SignatureAggregateComponents-2"),
                "SignatureInformation",
                "sac:SignatureInformation",
            ),
            (
                format!("{UBL}SignatureBasicComponents-2"),
                "ReferencedSignatureID",
                "sbc:ReferencedSignatureID",
            ),
            (
                "http://www.w3.org/2000/09/xmldsig#".to_owned(),
                "SignatureValue",
                "ds:SignatureValue",
            ),
        ] {
            let path = |name| format!("/Q{{{UBL}Invoice-2}}Invoice[1]/Q{{{namespace}}}{name}[1]");
            let short = |name| short(&path(name)).unwrap();
            assert_eq!(short(name), format!("/Invoice/{expected}[1]"));
            assert_eq!(known(&element(&format!("{{{namespace}}}{name}"))), expected);
            // A name somebody made up stays hidden there too.
            assert_eq!(short("ReviewCanary"), "/Invoice/*[1]");
            assert!(!masked(path("ReviewCanary")).contains("Canary"));
        }
    }

    #[test]
    fn an_element_of_another_namespace_keeps_its_name_to_itself() {
        for (expanded, short, safe) in [
            (
                "{urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2}ID",
                "cbc:ID",
                "cbc:ID",
            ),
            (
                "{urn:oasis:names:specification:ubl:schema:xsd:Invoice-2}Invoice",
                "Invoice",
                "Invoice",
            ),
            ("{urn:XX00TEST}XX00TEST", "XX00TEST", "*"),
            ("XX00TEST", "XX00TEST", "*"),
        ] {
            assert_eq!(element(expanded), short);
            assert_eq!(known(short), safe);
        }
        assert_eq!(known("cbc:XX00 TEST"), "*");
        assert_eq!(known("x:ID"), "*");
    }

    #[test]
    fn a_made_up_name_in_a_known_namespace_is_not_shown() {
        let data = "urn:un:unece:uncefact:data:standard:";
        let ram = format!("{data}ReusableAggregateBusinessInformationEntity:100");
        for (root, namespace) in [
            (
                format!("/Q{{{UBL}Invoice-2}}Invoice[1]"),
                format!("{UBL}CommonBasicComponents-2"),
            ),
            (
                format!("/Q{{{data}CrossIndustryInvoice:100}}CrossIndustryInvoice[1]"),
                ram,
            ),
        ] {
            for step in [
                format!("/Q{{{namespace}}}ReviewCanary[2]"),
                format!("/*:ReviewCanary[namespace-uri()='{namespace}'][2]"),
                "/@ReviewCanary".to_owned(),
            ] {
                let long = format!("{root}{step}");
                for path in [short(&long).unwrap(), masked(long)] {
                    assert!(!path.contains("Canary") && path.contains('*'), "{path}");
                }
            }
            assert_eq!(
                known(&element(&format!("{{{namespace}}}ReviewCanary"))),
                "*"
            );
            // The place of a real element stays exactly as the engine wrote it.
            let real = format!("{root}/Q{{{namespace}}}ID[1]/@schemeID");
            assert_eq!(masked(real.clone()), real);
        }
        for name in ["-:Invoice", "@:schemeID", "", ":", "cbc:"] {
            assert_eq!(known(name), "*", "{name}");
        }
    }

    #[test]
    fn nothing_else_gets_through() {
        let root = format!("/Q{{{UBL}Invoice-2}}Invoice[1]");
        assert_eq!(
            short(&format!("{root}/Q{{urn:XX00TEST}}XX00TEST[3]")).as_deref(),
            Some("/Invoice/*[3]")
        );
        // The masker may have replaced a part of a name.
        assert_eq!(
            short(&root.replace("Invoice[", "***[")).as_deref(),
            Some("/*")
        );
        for odd in [
            String::new(),
            "XX00TEST".into(),
            "/Invoice/Secret Name".into(),
            format!("{root}/text()"),
            format!("{root}[. = 'XX00TEST']"),
            format!("{root}/@XX00 TEST"),
            root.replace("[1]", "[XX00TEST]"),
        ] {
            assert_eq!(short(&odd), None, "{odd}");
        }
    }
}
