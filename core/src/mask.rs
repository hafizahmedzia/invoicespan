use roxmltree::Document;
use std::collections::BTreeSet;

pub(crate) struct Mask(Vec<String>);
impl Mask {
    pub fn collect(doc: &Document<'_>) -> Self {
        let mut values = BTreeSet::new();
        for n in doc.descendants().filter(|n| n.is_element()) {
            let parent = n
                .parent_element()
                .map(|p| p.tag_name().name())
                .unwrap_or_default();
            let under = |name| n.ancestors().skip(1).any(|p| p.tag_name().name() == name);
            let sensitive = match n.tag_name().name() {
                "Name" => matches!(parent, "PartyName" | "Contact" | "PayeeFinancialAccount"),
                "RegistrationName" => parent == "PartyLegalEntity",
                "CompanyID" => matches!(parent, "PartyTaxScheme" | "PartyLegalEntity"),
                "ID" => {
                    matches!(
                        parent,
                        "PartyIdentification"
                            | "PayeeFinancialAccount"
                            | "FinancialInstitutionBranch"
                    ) || under("PaymentMandate")
                }
                "PrimaryAccountNumberID" => parent == "CardAccount",
                "EndpointID" | "ElectronicMail" | "Telephone" => true,
                _ => false,
            };
            if !(sensitive || under("PostalAddress") || under("Address")) {
                continue;
            }
            let joined: String = n
                .children()
                .filter(|c| c.is_text())
                .filter_map(|c| c.text())
                .collect();
            let value = joined.trim();
            if !value.is_empty() {
                values.insert(value.to_owned());
                values.insert(value.split_ascii_whitespace().collect::<Vec<_>>().join(" "));
            }
        }
        let mut values: Vec<_> = values.into_iter().collect();
        values.sort_by_cached_key(|s| std::cmp::Reverse(s.chars().count()));
        Self(values)
    }
    pub fn apply(&self, mut text: String) -> String {
        for v in &self.0 {
            if !text.contains(v) {
                continue;
            }
            if v.chars().count() >= 3 {
                text = text.replace(v, "***");
                continue;
            }
            let mut output = String::new();
            let mut pos = 0;
            for (i, _) in text.match_indices(v) {
                let end = i + v.len();
                if !text[..i]
                    .chars()
                    .next_back()
                    .is_some_and(char::is_alphanumeric)
                    && !text[end..]
                        .chars()
                        .next()
                        .is_some_and(char::is_alphanumeric)
                {
                    output.push_str(&text[pos..i]);
                    output.push_str("***");
                    pos = end;
                }
            }
            output.push_str(&text[pos..]);
            text = output;
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_and_normalised() {
        let xml =
            Document::parse("<PartyName><Name>Long  XX00TEST\nName</Name></PartyName>").unwrap();
        assert_eq!(
            Mask::collect(&xml).apply("Long  XX00TEST\nName and Long XX00TEST Name!".into()),
            "*** and ***!"
        );
    }
    #[test]
    fn short_unicode_words() {
        let xml =
            Document::parse("<Contact><Name>Q</Name><Telephone>Ö2</Telephone></Contact>").unwrap();
        assert_eq!(
            Mask::collect(&xml).apply("Q Ö2 1Q Q9 Ö2A xÖ2! (Ö2)".into()),
            "*** *** 1Q Q9 Ö2A xÖ2! (***)"
        );
    }
    #[test]
    fn bank_contact_tax_and_address() {
        let xml=Document::parse("<R><PartyTaxScheme><CompanyID>TestVAT</CompanyID></PartyTaxScheme><PaymentMandate><Account><ID>TestIBAN</ID></Account></PaymentMandate><PostalAddress><AddressLine><Line>TestStreet</Line></AddressLine></PostalAddress><ElectronicMail>TestEmail</ElectronicMail></R>").unwrap();
        assert_eq!(
            Mask::collect(&xml).apply("TestVAT TestIBAN TestStreet TestEmail".into()),
            "*** *** *** ***"
        );
    }
}
