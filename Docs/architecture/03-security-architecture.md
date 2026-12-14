Document Status: Draft (P0, 2026-12-14; gap-finder P0G-02/09/14 ke baad). Asal faisle: [ADR-003](../decisions/ADR-003-v1-hadein.md) (data), [ADR-004](../decisions/ADR-004-p0-prototype.md) D-05.

# Security Architecture (P0)

## Threat Model

| Kya bachana hai | Khatra | Bachao |
| --- | --- | --- |
| Invoice ka karobari data (naam, pata, VAT ID, IBAN) | CI logs, JSON artifact, file ke naam, parser/XSD ke error, crash report, temp file mein leak | Fail-closed masking, sirf UTF-8, XSD matn kabhi nahin, koi temp copy nahin, panic handling, privacy test |
| User ki machine | Kharab ya bana hua XML (XXE, bomb, gehri nesting, bara file) | Hamara DOCTYPE check (engine se pehle); depth 256; size cap 20 MiB parhte waqt; folder mein symlink follow nahin |
| Durust nateeja | Ghalat PASS (engine crash, rules ki jagah kuch aur) | `fail_closed(true)`, adhoori jaanch `INCOMPLETE`, rules ka pinned SHA-256, conformance job |
| Rules ki supply chain | Badle hue rules download | Engine ke pins akela authority ([02](02-data-model.md#rules-ki-pehchan-p0g-03)), atomic install; hash na mile → exit 5 |
| Hamari dependencies | Kharab crate, license masla | `Cargo.lock`, `cargo deny` (advisories, licenses), nayi dependency owner se |
| Repo | Secrets ya asal invoices commit | gitleaks (local aur CI), sirf farzi fixtures |

**Trust boundaries:** (1) invoice file → `core` (anjaana input), (2) internet → rules cache (sirf `rules fetch`, hash se), (3) `ispan` output → CI logs aur artifacts (doosre log parh sakte hain).

## Masking

Value-based (D-05), **fail-closed** (P0G-02).

### Engine aur hamara reader ek hi input dekhte hain

Engine tak sirf woh document jata hai jo hamare D1–D4 ([04](04-api-contracts.md#nateeja-ka-silsila-exit-code-kaise-tay-hota-hai)) se guzra: UTF-8, DOCTYPE nahin, roxmltree se parse, depth 256 tak. Is liye engine jo bhi document parhta hai, hamara mask set usi ka bana hota hai. Engine ki UTF-16 aur purani encodings P0 mein `UNSUPPORTED_ENCODING` (exit 2). Parse na ho to engine chalta hi nahin, aur output mein sirf hamara code aur line/column, parser ka matn nahin.

### Mask set

`mask.rs` parsed tree se in elements ka text jama karta hai (local naam, kisi bhi gehrai par; trim ke baad khaali nahin):

| Field | UBL jagah |
| --- | --- |
| Naam | `cac:PartyName/cbc:Name`, `cac:PartyLegalEntity/cbc:RegistrationName`, `cac:Contact/cbc:Name`, `cac:PayeeFinancialAccount/cbc:Name` |
| Pata | `cac:PostalAddress` aur `cac:Address` ke har bache ka text (`StreetName`, `AdditionalStreetName`, `BuildingNumber`, `CityName`, `PostalZone`, `CountrySubentity`, `cac:AddressLine/cbc:Line`) |
| VAT/tax ID | `cac:PartyTaxScheme/cbc:CompanyID`, `cac:PartyLegalEntity/cbc:CompanyID` |
| Party ID | `cbc:EndpointID`, `cac:PartyIdentification/cbc:ID` |
| Bank | `cac:PayeeFinancialAccount/cbc:ID`, `cac:FinancialInstitutionBranch/cbc:ID`, `cac:PaymentMandate//cbc:ID`, `cac:CardAccount/cbc:PrimaryAccountNumberID` |
| Rabta | `cbc:ElectronicMail`, `cbc:Telephone` |

### Kya masked hota hai

| Output | Masked mode mein |
| --- | --- |
| Schematron finding ka `message` | Mask set ki values `***` se badli: 3+ characters wali values har jagah (lambi pehle), 1–2 characters wali sirf poore lafz ke taur par (dono taraf harf/number na ho) |
| Schema (XSD) error | Engine ka matn **kabhi nahin**; sirf hamara template: `Schema error (<kind>) in element <naam>` + line/column |
| Engine/parser ke errors | Kabhi matn nahin; sirf hamara code aur template |
| `path` | Mask set ki 3+ character values `***` (agar file ke naam mein IBAN jaisi value ho) |
| `location` | Engine ka XPath (structure); phir bhi upar wala badlao |
| Rule ID, severity, BT, stylesheet, verdict, codes, hashes, hamari wazahat | Masked nahin (in mein invoice ki values nahin hotin; badlao se bigarte) |

- Raqam, tareekh aur codes masked nahin (fix ke liye zaroori). `Candidate`.
- Masking P0-02 se hi har output par (text, JSON, stderr), P0-03 mein nahin; koi unmasked output kisi unit mein nahin.
- Masking ek saada function hai jo string leta aur string deta; is ke fail hone ka raasta nahin. Set na ban sake (parse fail) to engine chalta hi nahin, is liye "set ke baghair output" ki haalat mumkin nahin.

### `--show-values`

- Masking band, `masked: false`, summary mein "values shown".
- CLI ijazat tab deti hai jab **stdout aur stderr dono terminal hon aur `CI` env set na ho**; warna run R4 par ruk jata hai (`SHOW_VALUES_NOT_ALLOWED`, exit 2). Is tarah file mein redirect, pipe aur CI mein asal values nahin jatin. `Candidate`, owner tasdeeq (P0G-09).
- Library (`CheckOptions.show_values`) mein yeh qaida caller ki zimmedari; core khud nahin rokta.

## Invoice Data Ke Qaiday

- Document sirf `Vec<u8>` memory mein; runtime code mein disk par likhna mana. `clippy.toml` `disallowed-methods` (`std::fs::write`, `std::fs::File::create`, `std::fs::OpenOptions::open`, `std::env::temp_dir`) `core` aur `cli` par; rules cache ka likhna sirf engine ke andar. Tests mein `#[allow]` ke saath.
- Logging library nahin (P0); stderr par sirf hamare template messages.
- Panic: [04-api-contracts](04-api-contracts.md#panic-aur-crash). Payload, location, backtrace kabhi nahin; `RUST_BACKTRACE` ka asar nahin.

## Rules Ki Supply Chain

- Rules sirf `einvoice-validator` ke pinned sources aur SHA-256 se (feature `fetch`); InvoiceSpan apne URL ya hash nahin banata (P0).
- Cache folder user ka; `ispan` doosri jagah nahin likhta.
- Ctrl-C ya beech mein fail: engine ka atomic rename, aadha cache nahin (Break-It test).

## Dependencies Aur CI

- `deny.toml`: allowed licenses sirf aam permissive (Apache-2.0, MIT, BSD-2/3, ISC, Unicode-3.0, Zlib). `einvoice-validator` aur us ke apne crates ke EUPL-1.2, `LicenseRef-*` aur `W3C-19980720` sirf per-crate `exceptions` se, koi broad chhoot nahin. Advisories deny; anjaani git sources deny.
- **License record (P0-01, Codex):** report mein har crate ka license (`cargo deny list`), aur har bahar se aane wali file (Peppol archive GitHub se, ISO skeleton Maven Central se, CEN): source, version, license, aur istemal (user ki machine par download, repo/binary mein nahin). Yeh qanooni clearance nahin; OpenPeppol ka huqooq ka sawal owner ka (pilot se pehle).
- Har GitHub Action full SHA par; `permissions: contents: read`; secrets ki zaroorat nahin.
- gitleaks CI mein aur har push se pehle.
