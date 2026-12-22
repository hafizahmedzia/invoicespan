Document Status: Locked ("Architecture Baseline v1 — Locked", owner, 2026-12-22, chat; [ADR-008](../decisions/ADR-008-cli-v1.md)). Badalna sirf owner ki haan se. P0 ka hissa (2026-12-14; gap-finder P0G-02/09/14 aur dobara jaanch P0R-01/04/05 ke baad). Asal faisle: [ADR-003](../decisions/ADR-003-v1-hadein.md) (data), [ADR-004](../decisions/ADR-004-p0-prototype.md) D-05.

# Security Architecture (P0)

## Threat Model

| Kya bachana hai | Khatra | Bachao |
| --- | --- | --- |
| Invoice ka karobari data (naam, pata, VAT ID, IBAN) | CI logs, JSON artifact, file ke naam, parser/XSD ke error, crash report, temp file mein leak | Fail-closed masking, sirf UTF-8, XSD matn kabhi nahin, koi temp copy nahin, panic handling, privacy test |
| User ki machine | Kharab ya bana hua XML (XXE, bomb, gehri nesting, bara file) | Hamara DOCTYPE check (engine se pehle); depth 256; size cap 20 MiB parhte waqt; folder mein symlink follow nahin |
| Durust nateeja | Ghalat PASS (engine crash, rules ki jagah kuch aur) | `fail_closed(true)`, adhoori jaanch `INCOMPLETE`, rules ka pinned SHA-256, conformance job |
| Rules ki supply chain | Badle hue rules download | Engine ke pins akela authority ([02](02-data-model.md#rules-ki-pehchan-p0g-03-p0r-03)), aadha pack kabhi `Cached` nahin; hash na mile → exit 5 |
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

CII (V1-13) mein har private cheez ek hi dabbe mein hoti hai, is liye us dabbe ke andar ka **sara** text, na ke chune hue fields:

| Dabba (naam ka aakhri hissa) | Kya |
| --- | --- |
| `…TradeParty` | Naam, pata, rabta, VAT aur tax ID, party ID, electronic address: seller, buyer, payee, tax representative, ship-to |
| `…CreditorFinancialAccount`, `…DebtorFinancialAccount`, `…CreditorFinancialInstitution`, `…DebtorFinancialInstitution` | IBAN, account number aur naam, BIC |
| `…SettlementFinancialCard` | Card number aur naam |
| `CreditorReferenceID`, `DirectDebitMandateID` (khud element) | SEPA creditor aur mandate ID |

### Kya masked hota hai

| Output | Masked mode mein |
| --- | --- |
| Schematron finding ka `message` | Mask set ki values `***` se badli: 3+ characters wali values har jagah (lambi pehle), 1–2 characters wali sirf poore lafz ke taur par (dono taraf harf/number na ho). Har value do shaklon mein dhoondi jati hai: trim ki hui, aur XML whitespace (space, tab, newline) ke silsile ek space mein badal kar, kyunke engine finding ka matn isi tarah normalize karta hai (`normalize_space`, `report.rs` 0.4.0) |
| Schema (XSD) error | Engine ka matn **kabhi nahin**; sirf hamara template: `Schema error (<kind>) in element <naam>` + line/column |
| Engine/parser ke errors | Kabhi matn nahin; sirf hamara code aur template |
| `path` | **Kabhi nahin** (P0R-01). Entry ki pehchan sirf `#n` (input number); neeche "File Ka Naam" |
| `location` | Engine ka XPath (structure); phir bhi upar wala badlao |
| Rule ID, severity, BT, stylesheet, verdict, codes, hashes, hamari wazahat | Masked nahin (in mein invoice ki values nahin hotin; badlao se bigarte) |

- Raqam, tareekh aur codes masked nahin (fix ke liye zaroori). `Candidate`.
- Masking P0-02 se hi har output par (text, JSON, stderr), P0-03 mein nahin; koi unmasked output kisi unit mein nahin.
- Masking ek saada function hai jo string leta aur string deta; is ke fail hone ka raasta nahin. Set na ban sake (parse fail) to engine chalta hi nahin, is liye engine ka matn "set ke baghair" kabhi nahin dikhta. Jahan matn ko mehfooz banana mumkin na ho (D1–D5, engine errors), sirf hamara template.

### File Ka Naam (P0R-01)

File ya folder ka naam user ka diya hota hai magar us mein invoice ki value ho sakti hai (maslan `XX00TEST1234.xml` jaisa IBAN wala naam). D1–D4 par file parse hi nahin hoti, is liye us ke liye mask set nahin banta; aur set ho bhi to 1–2 character values path mein nahin pakri jatin. Is liye fail-closed:

- Masked mode mein `ispan` kisi output (text, JSON, stderr) mein user ka diya ya folder se mila raasta nahin likhta, chahe file sahi ho ya kharab.
- Har entry ki pehchan `#n`: report ki tarteeb mein 1 se number. Tarteeb pakki hai ([04](04-api-contracts.md#input)): inputs user ki tarteeb mein, folder ki files naam ke bytes ki tarteeb mein. User `#n` ko apni command aur `ls` se mila sakta hai.
- stdin ka naam `<stdin>` (invoice data nahin) dikhaya ja sakta hai.
- Asal raasta sirf `--show-values` ke saath (neeche ki shart).
- `Approved` ([ADR-005](../decisions/ADR-005-p0-owner-faisle.md) F-07, owner 2026-12-14): [product design](../prd/00-product-design.md) section 7 "Data Ki Hifazat" logs mein file ka naam dikhane ki ijazat deta tha; owner ne yeh sakht qaida chuna (sawal 7, [Claude ki report](../reports/claude-p0-recheck-fixes-2026-12-14.md#owner-ke-sawal)).

### `--show-values`

- Masking band (values aur file ke raaste dono), `masked: false`, summary mein "values shown".
- **Maqsad, `Approved`:** values sirf user ki apni marzi se aur sirf local ([product design](../prd/00-product-design.md) section 7); CI aur artifact mein kabhi nahin.
- **Tareeqa, `Approved` ([ADR-005](../decisions/ADR-005-p0-owner-faisle.md) F-01, owner 2026-12-14):** CLI ijazat tab deti hai jab **stdout aur stderr dono terminal hon aur `CI` env set na ho**; warna run R4 par ruk jata hai (`SHOW_VALUES_NOT_ALLOWED`, exit 2). Is tarah file mein redirect, pipe aur CI mein asal values nahin jatin. Flag aur R4 P0-03 mein hain ([roadmap](../roadmap/phase-00-roadmap.md)).
- Library (`CheckOptions.show_values`) mein yeh qaida caller ki zimmedari; core khud nahin rokta.

## Invoice Data Ke Qaiday

- Document sirf `Vec<u8>` memory mein; runtime code mein disk par likhna mana. `clippy.toml` `disallowed-methods` (`std::fs::write`, `std::fs::File::create`, `std::fs::OpenOptions::open`, `std::env::temp_dir`) `core` aur `cli` par; rules cache ka likhna sirf engine ke andar. Tests mein `#[allow]` ke saath.
- Logging library nahin (P0); stderr par sirf hamare template messages.
- Panic: [04-api-contracts](04-api-contracts.md#panic-aur-crash). Payload, location, backtrace kabhi nahin; `RUST_BACKTRACE` ka asar nahin.

## Rules Ki Supply Chain

- Rules sirf `einvoice-validator` ke pinned sources aur SHA-256 se (feature `fetch`); InvoiceSpan apne URL ya hash nahin banata (P0).
- Cache folder user ka; `ispan` doosri jagah nahin likhta.
- Ctrl-C ya beech mein fail: aadha pack kabhi `Cached` nahin. Lekin engine purana pack do renames se badalta hai, is liye beech mein rukne par pichli haalat `Missing` ho sakti hai (tafseel [04](04-api-contracts.md#rules-fetch), P0R-04).

## Dependencies Aur CI

- `deny.toml`: allowed licenses sirf aam permissive: Apache-2.0, MIT, BSD-3-Clause, ISC, Unicode-3.0, Zlib (BSD-2-Clause list mein nahin; kisi dependency ko chahiye ho to owner ki manzoori se jode). Baqi sirf per-crate `exceptions` se, koi broad chhoot nahin: `einvoice-validator` ke EUPL-1.2, `LicenseRef-*` aur `W3C-19980720`; `einvoice-xsd` ke `LicenseRef-*` aur `W3C-19980720`; aur `webpki-roots` ka CDLA-Permissive-2.0 (Mozilla root certificates, engine ki `fetch` feature). Advisories deny; anjaani git sources deny.
- **License record (P0-01, Codex):** report mein har crate ka license (`cargo deny list`), aur har bahar se aane wali file (Peppol archive GitHub se, ISO skeleton Maven Central se, CEN): source, version, license, aur istemal (user ki machine par download, repo/binary mein nahin). Yeh qanooni clearance nahin; OpenPeppol ka huqooq ka sawal owner ka (pilot se pehle).
- Har GitHub Action full SHA par; `permissions: contents: read`; secrets ki zaroorat nahin.
- gitleaks CI mein aur har push se pehle.

## V1 Ke Izafe

`Approved` ([ADR-008](../decisions/ADR-008-cli-v1.md)). Masking, exit codes, "invoice disk par nahin" aur `--show-values` ke qaide waise hi.

| Nayi cheez | Khatra | Bachao |
| --- | --- | --- |
| Compare ki doosri report | Values doosre raaste se nikal jayen | Dono reports ek hi mask se; privacy test `--compare` par bhi |
| XRechnung ke messages | Naye rules, naya matn | Peppol, CEN aur XRechnung ki sab stylesheets dekhi gayin: message mein invoice ka hissa sirf element ka naam aur `@mimeCode`. Phir bhi har message mask se guzarta hai |
| Extension aur CVD ki nayi jagahein | Mask set mein na hon | Privacy test Extension aur Credit Note ki farzi files par; naam, pata aur bank ki har jagah mein pehchani value |
| CII (V1-13) | Element ke naam alag; purani fehrist kuch na pakarti | Dabbe ke hisaab se masking (upar); privacy, contracts aur support test ek farzi CII par bhi |
| `PROFILE_MISMATCH` | BT-24 ki value dikh jaye | Message hamara template, value nahin |
| Support report | User ise bahar bhejta hai; masking sirf pehchani hui values chhupati hai | Masking par bharosa nahin: rule ka paigham aur file ka naam jate hi nahin, jagah sirf jaane pehchane element ke naam aur number, anjaana profile naam nahin. `scripts/v1_support.py` har field ginta hai aur invoice ki har value report mein dhoondta hai |
| `ispan-selection.toml` | Runtime code pehli dafa disk par likhta hai | Ek hi function mein `#[allow(clippy::disallowed_methods)]`; sirf profile ka naam aur version, sirf cache folder mein. Privacy test dekhe ke `check` ke baad disk par kuch naya nahin |
| `vendor/` | Kisi ne chupke se engine badal diya | `check_vendor.py` har CI run mein: asal package ka SHA-256 + chhota patch, aur kuch nahin |
| Peppol 3.1.0 ki pins hamari | Hash ghalat likha ho | Archive ka hash do alag dafa download se; compile ka nateeja 12,050 files par asal rules (Saxon) se mila; conformance har dafa |
| Release binaries | Badli hui binary | SHA-256 ki fehrist; build sirf CI mein, actions full SHA par, `permissions: contents: read`. Signing Phase 3 ka faisla |

KoSIT ki XRechnung configuration Apache-2.0 hai (repo ka LICENSE, 2026-12-22 ko dekha). Phir bhi Peppol ki tarah user ki machine par download hoti hai, binary mein nahin.
