Document Status: Draft (P0, 2026-12-14). Asal faisle: [ADR-003](../decisions/ADR-003-v1-hadein.md) (data), [ADR-004](../decisions/ADR-004-p0-prototype.md) D-05.

# Security Architecture (P0)

## Threat Model

| Kya bachana hai | Khatra | Bachao |
| --- | --- | --- |
| Invoice ka karobari data (naam, pata, VAT ID, IBAN) | CI logs, JSON artifact, crash report, temp file mein leak | Default masking, koi temp copy nahin, panic hook, privacy test |
| User ki machine | Kharab ya bana hua XML (XXE, bomb, gehri nesting, bara file) | Engine DOCTYPE mana karta hai; depth limit; size cap 20 MiB; folder mein symlink follow nahin |
| Durust nateeja | Ghalat PASS (engine crash, rules ki jagah kuch aur) | `fail_closed(true)`, adhoori jaanch `INCOMPLETE`, rules ka pinned SHA-256, conformance job |
| Rules ki supply chain | Badle hue rules download | Engine ke pins (archive SHA-256), atomic install; hash na mile → exit 5 |
| Hamari dependencies | Kharab crate, license masla | `Cargo.lock`, `cargo deny` (advisories, licenses), nayi dependency owner se |
| Repo | Secrets ya asal invoices commit | gitleaks (local aur CI), sirf farzi fixtures |

**Trust boundaries:** (1) invoice file → `core` (anjaana input), (2) internet → rules cache (sirf `rules fetch`, hash se), (3) `ispan` output → CI logs aur artifacts (doosre log parh sakte hain).

## Masking

Value-based (D-05). `mask.rs` roxmltree se document memory mein parhta hai (DOCTYPE mana, depth limit wahi jo engine ki), aur in elements ka text aur in attributes ki values ek set mein jama karta hai:

| Field | UBL jagah (local names, kisi bhi gehrai par) |
| --- | --- |
| Naam | `cac:PartyName/cbc:Name`, `cac:PartyLegalEntity/cbc:RegistrationName`, `cac:Contact/cbc:Name`, `cac:PayeeFinancialAccount/cbc:Name` |
| Pata | `cac:PostalAddress` aur `cac:Address` ke har bache ka text (`StreetName`, `AdditionalStreetName`, `CityName`, `PostalZone`, `CountrySubentity`, `cac:AddressLine/cbc:Line`) |
| VAT/tax ID | `cac:PartyTaxScheme/cbc:CompanyID`, `cac:PartyLegalEntity/cbc:CompanyID` |
| Party ID | `cbc:EndpointID`, `cac:PartyIdentification/cbc:ID` |
| Bank | `cac:PayeeFinancialAccount/cbc:ID`, `cac:FinancialInstitutionBranch/cbc:ID`, `cac:PaymentMandate//cbc:ID`, `cac:CardAccount/cbc:PrimaryAccountNumberID` |
| Rabta | `cbc:ElectronicMail`, `cbc:Telephone` |

- Har output string (finding ka `message`, `location`, error `message`, text report ki har line) mein set ki har value (3 characters se lambi, trimmed) `***` se badli jati hai; lambi value pehle (taa-ke hissa reh na jaye).
- `location` (XPath) mein values aam taur par nahin hotin, phir bhi wahi badlao.
- Rule ID, BT, shiddat, file ka naam aur hamari wazahat masked nahin.
- `--show-values`: masking band, `masked: false`; `CI=true` ho to exit 2 (`Candidate`, [02-roles](../prd/02-roles-permissions.md)).
- XML parse na ho to set khaali; tab engine bhi `NOT_XML` dega aur koi finding message nahin hogi.
- Raqam, tareekh aur codes masked nahin (P0), kyunke fix ke liye zaroori; `Candidate`.

## Invoice Data Ke Qaiday

- Document sirf `Vec<u8>` memory mein; `std::fs::write`, temp files, `tempfile` crate (sirf tests mein) `core` aur `cli` ke runtime code mein nahin. Codex ek test rakhe jo source mein in ka istemal pakre (grep test ya clippy `disallowed_methods`).
- Logging library nahin (P0); stderr par sirf hamare messages, bina invoice values.
- Panic hook (`cli/src/main.rs`): `std::panic::set_hook` sirf "internal error, please report: <tool version>" likhe; panic payload ya backtrace nahin (us mein data ho sakta hai). Exit 3. `RUST_BACKTRACE` ko ignore.
- Error messages mein invoice ka koi hissa nahin; sirf code, file ka naam, line number.

## Rules Ki Supply Chain

- Rules sirf `einvoice-validator` ke pinned sources aur SHA-256 se (feature `fetch`); InvoiceSpan apne URL ya hash nahin banata (P0).
- Cache folder user ka; `ispan` doosri jagah nahin likhta.
- Ctrl-C ya beech mein fail: engine ka atomic rename, aadha cache nahin (Break-It test).

## Dependencies Aur CI

- `deny.toml`: allowed licenses (Apache-2.0, MIT, BSD-2/3, ISC, Unicode-3.0, Zlib, EUPL-1.2 sirf `einvoice-validator` aur us ke crates ke liye, aur engine ke `LicenseRef-*` aur `W3C-19980720`); advisories deny; anjaani git sources deny.
- Har GitHub Action full SHA par; `permissions: contents: read`; secrets ki zaroorat nahin.
- gitleaks CI mein aur har push se pehle.
