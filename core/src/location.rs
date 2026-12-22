//! Element names and positions, never a value.

/// The usual prefix of an invoice namespace, UBL or CII. The document element of UBL has none.
fn prefix(namespace: &str) -> Option<&'static str> {
    Some(match namespace {
        "urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
        | "urn:oasis:names:specification:ubl:schema:xsd:CreditNote-2" => "",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2" => "cac:",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2" => "cbc:",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonExtensionComponents-2" => "ext:",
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

/// The location of a finding as a short path: `/Invoice/cac:TaxTotal[1]`. An element of a
/// namespace we do not know becomes `*`. `None` for anything that is not such a path.
pub(crate) fn short(location: &str) -> Option<String> {
    if location == "/" {
        return Some(location.into());
    }
    let mut path = String::new();
    let mut rest = location;
    while !rest.is_empty() {
        let step = rest.strip_prefix('/')?;
        if let Some(attribute) = step.strip_prefix('@') {
            return is_name(attribute).then(|| format!("{path}/@{attribute}"));
        }
        // `Q{namespace}Name[1]` or `*:Name[namespace-uri()='namespace'][1]`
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
        let position: usize = position.parse().ok()?;
        path.push('/');
        match prefix(namespace) {
            Some(known) if is_name(name) => path.extend([known, name]),
            _ => path.push('*'),
        }
        if path.rfind('/') != Some(0) {
            path.push_str(&format!("[{position}]"));
        }
        rest = tail;
    }
    (!path.is_empty()).then_some(path)
}
/// What [`element`] returned, or `*` when the element is of a namespace we do not know.
pub(crate) fn known(element: &str) -> &str {
    let name = match element.split_once(':') {
        Some(("cac" | "cbc" | "ext" | "rsm" | "ram" | "udt" | "qdt", name)) => name,
        None if matches!(element, "Invoice" | "CreditNote") => element,
        _ => "",
    };
    if is_name(name) { element } else { "*" }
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
        for name in ["rsm:CrossIndustryInvoice", "ram:ID", "udt:ID", "qdt:ID"] {
            assert_eq!(known(name), name);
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
