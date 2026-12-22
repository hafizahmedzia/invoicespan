Document Status: Locked (ADR; faisla neeche Status line mein; append-only)

# ADR-003: V1 Ki Hadein: Unsupported, Exit Codes, Data Aur Licenses

- **Date:** 2026-12-14
- **Status:** Accepted (default, 2026-12-14; owner ko bataya gaya, woh badal sakte hain). [ADR-002](ADR-002-engine-slot.md) ka "Java fallback" wala hissa aur [ADR-001](ADR-001-public-open-source.md) ka "rules pack Apache-2.0" wala hissa is ADR se wazeh hota hai.

## Context

Codex ke `gap-finder quick` (2026-12-14) ne product design mein 6 High kamiyan payin. In mein se chaar faisle maangti thin:

- ADR-002 mein "user ko Java nahin chahiye" aur "Rust fail ho to Java fallback" aapas mein takrate the.
- "Invoices kabhi save nahin" ka wada logs, reports aur temp files tak nahin pohanchta tha.
- ADR-001 poore rules pack ko Apache-2.0 kehta hai, lekin CEN rules EUPL-1.2 hain, OpenPeppol ki license Pending hai, aur `einvoice-validator` ka package sirf MIT nahin.
- Exit codes adhoore the.

[Engine test](../architecture/validation-evidence.md) mein Peppol 3.1.0 `einvoice-validator` par bina tabdeeli load nahin hua.

## Decision

- **Java Ship Nahin:** user ko Java kabhi ship nahin hoga. KoSIT aur phive sirf CI aur testing mein reference.
- **Unsupported:** jo profile ya format engine ke paimane (product design section 4) poore na kare, woh `UNSUPPORTED` hai (exit code 4), jab tak tasdeeq shuda local engine na ho. Peppol 3.1.0 abhi isi mein hai.
- **Bahar Nahin Bhejna:** CLI invoice ko kabhi kisi hosted service ko khud-ba-khud nahin bhejega.
- **Exit Codes:** 0 kamyab (warnings samet), 1 validation fail, 2 kharab XML ya input, 3 engine failure ya adhoori jaanch, 4 unsupported profile ya version, 5 rules download ya configuration failure.
- **Batch:** poori command sab se bure nateeje ka code deti hai, is tarteeb se: 5 > 4 > 3 > 2 > 1 > 0. Khaali folder ya koi invoice na mile to 2.
- **Data:** default report mein hassas values (naam, pata, VAT ID, IBAN, account) masked; invoice ki koi temp copy disk par nahin; logs aur crash reports mein invoice ka matn nahin; support ke liye alag redacted report. Tafseel product design section 7.
- **Licenses Alag Alag:** InvoiceSpan ka apna code aur apni likhi wazahatein Apache-2.0. Bahar ki cheezein apni license par: CEN artifacts EUPL-1.2; KoSIT configuration Apache-2.0; OpenPeppol files Pending; `einvoice-validator` 0.4.0 ka package `MIT AND EUPL-1.2 AND LicenseRef-OASIS-Copyright-Notice AND LicenseRef-UN-CEFACT-Copyright-Notice AND W3C-19980720` (crates.io aur Cargo.toml, 2026-12-14). ADR-001 ka "rules pack Apache-2.0" sirf hamari apni files par laagu hai.
- **Binary Mein Rules:** kisi bahar ke rules pack ko public binary mein shamil karne ka faisla Pending, har pack ki redistribution tasdeeq hone tak. Tab tak rules user ki machine par official source se download aur hash check.

## Consequences

- V1 mein Peppol 3.1.0 tab tak nahin, jab tak `einvoice-validator` mein `format-integer` na aaye (upstream ya hamara chhota patch). 3.1.0 22 Feb 2027 se lazmi hai, is liye yeh Phase 1 ki pehli rukawat hai.
- Binary mein `einvoice-validator` ke default features ke saath EUPL aur doosri notices bhi jayengi; release mein un ki NOTICE files lazmi.
- Masked report se kabhi masla samajhna mushkil ho sakta hai; user apni marzi se `--show-values` jaisa option de sakta hai (naam Stage 7).
- CI mein Java (KoSIT, phive, Saxon) chahiye hoga.
