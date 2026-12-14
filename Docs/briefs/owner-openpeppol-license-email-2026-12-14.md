Document Status: Draft (2026-12-14; owner bhejenge, Claude ne kuch nahin bheja)

# Owner Ke Liye: OpenPeppol Ko License Ki Wazahat Ki Email

- **Kis Ke Liye:** owner (Ahmed)
- **Faisla:** [ADR-005](../decisions/ADR-005-p0-owner-faisle.md) F-06. Jawab bahari pilot (demand test hafta 3) se pehle chahiye.
- **Kahan bhejein:** OpenPeppol ki official site par unka contact ya Operating Office ka address khud dhoondein. Is draft mein koi address nahin, kyun ke hum ne koi tasdeeq shuda address nahin dekha.
- **Bhejne se pehle:** apna poora naam aur GitHub repo ka link (agar dena chahein) daal dein. Koi invoice, customer data ya secret na jorein.
- **Jawab aaye to:** Claude ko dein; ADR-003/ADR-004 D-07 ka faisla naye ADR mein.

## Subject

Licence terms for Peppol BIS Billing 3.0 validation artefacts in an open-source tool

## Body

Hi OpenPeppol team,

I am building InvoiceSpan, a free and open-source command-line tool (Apache-2.0) that helps developers check their Peppol BIS Billing 3.0 invoices and understand validation errors. I would like to confirm the licence terms for the validation artefacts published at github.com/OpenPeppol/peppol-bis-invoice-3, since I could not find a LICENSE file in that repository.

Could you please confirm whether the following uses are allowed, and under which licence and attribution terms:

1. Downloading the Schematron and generated XSLT files from your official GitHub release at runtime, onto the user's own machine, with a hash check.
2. Using those files and your published test cases in our automated tests (CI), without committing them to our repository.
3. Redistributing the unmodified files inside our source repository or release binaries.
4. Quoting rule IDs and short rule messages in our own error explanations.

If some of these need a separate agreement or are not allowed, I would be grateful to know which ones, so we can keep the tool within your terms.

Thank you for your help.

Best regards,
Ahmed
