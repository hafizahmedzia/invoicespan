Document Status: Ready for owner lock (Architecture Baseline v1; Claude, 2026-12-17; V1 hissa neeche, S-1 se mashroot). P0 hissa (schema v0) bana hua: gap-finder P0G-03/05/08, P0R-01/03/05/07, P0S-01/04, aur 2026-12-15 ka wazahat contract.

# Data Model (P0)

Koi database nahin. Teen cheezein: memory ki types, JSON output (schema v0) aur `rules-pack` ki TOML files. Invoice kahin save nahin hoti.

## Rules Ki Pehchan (P0G-03, P0R-03)

- **Akela authority (`Approved`, BR-12, [ADR-005](../decisions/ADR-005-p0-owner-faisle.md) F-04):** `einvoice-validator` 0.4.0 ke pins aur catalogue. InvoiceSpan khud koi rules hash nahin likhta aur na banata. `rules-pack/profiles.toml` mein hash nahin.
- Do alag cheezein, do alag jagah:
  1. **Load hua pack** (`profile.rules`, run mein ek dafa, R6 ke baad): `FetchedRuleSet` se. `release` = `version()`. `sources` = `sources()` ki har entry `{ what, file, algorithm, digest }`, engine ke lafz bilkul waise (`algorithm` = `"SHA-256"`, `digest` chhote harf hex; koi badlao nahin) (Peppol 3.0.22: release archive aur ISO skeleton). `stylesheets` = `RuleSet::parse(fetched.manifest())?.stylesheets()` ki har entry `{ name, version, sha256 }`, poora 64 character SHA-256 (Peppol 3.0.22: `CEN-EN16931-UBL` 1.3.16 aur `PEPPOL-EN16931-UBL` 3.0.22). Pack load ho to dono lists kabhi khaali nahin; khaali hon to load `RULES_CORRUPT`.
  2. **Is file par jo waqai chala** (`documents[].checks`, har document ka): engine ki `Report` se, neeche "Fields".
- Text report ki aakhri lines mein sirf `rules archive sha256 0bec0d84c444`, yani **release archive** ke digest ke pehle 12 characters ([05](05-ui-design-system.md)); poori list JSON mein.
- Pack `Missing`/`Invalid`/mismatch ho to `profile.rules` = `null`; koi hash ghara nahin jata.

## JSON Report (schema v0)

`ispan check --format json`: stdout par ek object, **R1 aur panic ke ilawa** har haalat mein (neeche "Har Haalat Ka JSON"). Field naam `snake_case`, enum values `UPPER_SNAKE`. Neeche wale sab fields **hamesha maujood** (value `null` ho sakti hai jahan likha). Naya field jorna theek; naam badalna ya hatana `schema_version` barhata hai.

```json
{
  "schema_version": "0",
  "tool": { "name": "ispan", "version": "0.0.11" },
  "engine": { "name": "einvoice-validator", "version": "0.4.0" },
  "profile": {
    "id": "peppol",
    "version": "3.0.22",
    "rules": {
      "release": "3.0.22",
      "sources": [
        { "what": "the Peppol BIS Billing 3.0.22 release archive", "file": "peppol-bis-invoice-3-3.0.22.tar.gz", "algorithm": "SHA-256",
          "digest": "0bec0d84c444fd5afa3a4a2d6462e162afc157560bd100052b7e589bd94ebd13" },
        { "what": "the ISO Schematron skeleton of ph-schematron-isosch 10.3.1", "file": "ph-schematron-isosch-10.3.1.jar", "algorithm": "SHA-256",
          "digest": "f87dbacccf4a896ca315851107b2099ee210f83418cda6f65e8b1b87e3720bc0" }
      ],
      "stylesheets": [
        { "name": "CEN-EN16931-UBL", "version": "1.3.16", "sha256": "06a850a48703faa7e38cbcc7a8ded0f0645a941a0ee448598a02ae7197b86356" },
        { "name": "PEPPOL-EN16931-UBL", "version": "3.0.22", "sha256": "8c318aad5a3fc1fc69897422e1d2f631d8894069be5ac20e3475c7e6a2b62aeb" }
      ]
    }
  },
  "masked": true,
  "summary": {
    "entries": 3, "pass": 1, "fail": 1, "incomplete": 0, "unsupported": 1, "input_error": 0,
    "findings": 2, "explained_findings": 1, "exit_code": 4
  },
  "documents": [
    {
      "input": 1, "kind": "FILE", "path": null, "document_type": "UBL_INVOICE", "verdict": "FAIL",
      "checks": [
        { "name": "ubl-2.1", "kind": "SCHEMA", "sha256": null, "status": "RAN" },
        { "name": "CEN-EN16931-UBL", "kind": "STYLESHEET", "sha256": "06a850a48703faa7e38cbcc7a8ded0f0645a941a0ee448598a02ae7197b86356", "status": "RAN" },
        { "name": "PEPPOL-EN16931-UBL", "kind": "STYLESHEET", "sha256": "8c318aad5a3fc1fc69897422e1d2f631d8894069be5ac20e3475c7e6a2b62aeb", "status": "RAN" }
      ],
      "findings": [
        { "source": "SCHEMATRON", "rule_id": "PEPPOL-EN16931-R001", "severity": "FATAL", "stylesheet": "PEPPOL-EN16931-UBL",
          "location": "/Invoice", "line": null, "column": null, "bt": ["BT-23"],
          "message": "Business process MUST be provided.",
          "explanation": { "title": "Business process (BT-23) is missing", "why": "…", "fix": "…" } },
        { "source": "SCHEMA", "rule_id": null, "severity": "FATAL", "stylesheet": "ubl-2.1",
          "location": "cbc:IssueDate", "line": 12, "column": 5, "bt": [],
          "message": "Schema error (invalid value) in element cbc:IssueDate", "explanation": null }
      ],
      "error": null
    },
    { "input": 2, "kind": "FILE", "path": null, "document_type": "UBL_INVOICE", "verdict": "PASS",
      "checks": ["…pehli entry jaise teen, sab RAN…"], "findings": [], "error": null },
    { "input": 3, "kind": "FILE", "path": null, "document_type": "UBL_CREDIT_NOTE", "verdict": "UNSUPPORTED",
      "checks": [], "findings": [], "error": { "code": "NOT_SUPPORTED", "message": "UBL Credit Note is not supported in this version" } }
  ],
  "run_error": null
}
```

(`"…pehli entry jaise…"` aur neeche `"…upar wali…"` sirf is page par misaal chhoti karne ke liye hain; golden files aur asal JSON mein har jagah poore objects.)

### Fields

| Field | Qeemat |
| --- | --- |
| `profile` | Neeche "Har Haalat Ka JSON" |
| `profile.rules` | Load hua pack ("Rules Ki Pehchan" 1); R6 se pehle ya R6 par ruke to `null` |
| `masked` | Output par masking waqai lagi ya nahin: `false` sirf jab `--show-values` ki ijazat mili (R4 paar); R2–R6 par bhi `true` |
| `summary` | Sirf `documents` se gin kar banta hai; `entries` = `documents` ki ginti; `findings` aur `explained_findings` sab entries ka jor; `exit_code` = process ka exit code |
| `documents[].input` | Report mein 1 se number (`#n`); har haalat mein maujood |
| `documents[].kind` | `FILE`, `STDIN`, `FOLDER` (folder sirf `EMPTY_INPUT`/`READ_FAILED` ki entry ke liye) |
| `documents[].path` | Masked mode mein `null` (P0R-01, [03](03-security-architecture.md#file-ka-naam-p0r-01)); stdin par hamesha `"<stdin>"`; `--show-values` par user ka raasta |
| `document_type` | `UBL_INVOICE`, `UBL_CREDIT_NOTE`, `CII`, `UNKNOWN`, ya `null` (D1–D4 par, aur folder) |
| `verdict` | `PASS`, `FAIL`, `INCOMPLETE`, `UNSUPPORTED`, `INPUT_ERROR` |
| `checks[]` | Sirf jab engine ne **report wapas di** (D7/D8) to har **mutawaqqa** jaanch ki ek entry, manifest ki tarteeb mein: pehle schema, phir stylesheets. `{ "name", "kind": "SCHEMA" ya "STYLESHEET", "sha256", "status" }`. `status`: `RAN`, `FAILED` (report mein `failure`), ya `NOT_RUN` (report mein entry hi nahin). `sha256`: `RAN` aur `FAILED` par engine ki `StylesheetReport.sha256` (jo report mein hai); `NOT_RUN` par `null`, kyunke report nahin (pack mein likha hash `profile.rules` mein hai); schema par hamesha `null`. D1–D5 par, aur D6 par (engine ki seedhi ghalti, koi report nahin) `[]` |
| `findings[].source` | `SCHEMATRON` ya `SCHEMA` |
| `findings[].stylesheet` | Us jaanch ka `checks[].name` jis ne finding di |
| `findings[].rule_id` | Engine ki ID; engine ID na de to `null` (wazahat aur BT phir khaali; ID kabhi ghari nahin jati) |
| `findings[].location` | Schematron: engine ka XPath; engine khaali string de to `null`. Schema: element ka naam ya `null` |
| `findings[].line`, `column` | Schema errors par engine se, warna `null` |
| `findings[].message` | Masked ([03](03-security-architecture.md#masking)); schema error ka asal matn masked mode mein kabhi nahin |
| `findings[].explanation` | `null` jab wazahat nahin |
| `error` | Document: `PASS`/`FAIL` par `null`; warna `{ "code", "message" }` |
| `run_error` | Run ruka (R2–R6) to `{ "code", "message" }`; warna `null` |

- `message` hamesha hamare template se ya masked engine matn se; parser ke apne error ka matn kabhi nahin. Kisi `message` mein user ka raasta nahin.
- `PASS`/`FAIL` ke `checks` mein sab `RAN`. `INCOMPLETE` ki do qismein ([01](01-system-architecture.md#einvoice-validator-adapter) "Takmeel", P0S-01):

| Marhala | Kab | `checks` | `error.code` | Exit |
| --- | --- | --- | --- | --- |
| D6 | Engine ne seedhi ghalti di (maslan `Internal`, `Transform` bina schema error, naya variant), koi report nahin | `[]` (kisi khaas jaanch ko nakam kehna andaza hota) | `ENGINE_FAILED` | 3 |
| D6 | Engine ki `NotXml` ya depth ghalti | `[]` | `NOT_XML` / `TOO_DEEP` (verdict `INPUT_ERROR`) | 2 |
| D7 | Engine ne report di magar adhoori | Saari mutawaqqa entries (Peppol: schema aur do stylesheets), kam az kam ek `FAILED` ya `NOT_RUN` | `INCOMPLETE` | 3 |

- **Error codes (P0):** run: `BAD_ARGUMENT`, `NOT_SUPPORTED`, `SHOW_VALUES_NOT_ALLOWED` (P0-03 se), `RULES_MISSING`, `RULES_CORRUPT`, `RULES_MISMATCH`. Document: `READ_FAILED`, `TOO_LARGE`, `UNSUPPORTED_ENCODING`, `DOCTYPE_NOT_ALLOWED`, `NOT_XML`, `TOO_DEEP`, `NOT_SUPPORTED`, `ENGINE_FAILED`, `INCOMPLETE`, `EMPTY_INPUT`. Fetch (sirf exit code aur stderr): `FETCH_FAILED`. Har code ka kam az kam ek test, us unit mein jahan woh code banta hai ([roadmap](../roadmap/phase-00-roadmap.md)).
- **Jaanch ka tareeqa:** naya tool nahin. `RunReport` serde types hain; Codex har haalat ka golden JSON (`cli/tests/golden/*.json`) rakhe aur test exact milaye (version jaise badalne wale fields normalize kar ke). Summary ka hisaab test mein documents se dobara gina jaye. Jahan stdout khaali hona chahiye (R1, panic) wahan test khaali-pan milaye, JSON parse na kare. P0 mein koi JSON Schema file (`report-v0.schema.json`) nahin; shakal ki jaanch sirf `cli/tests/golden/` ke 35 golden JSON se hoti hai (D-03 se bahar tool nahin). Schema file baad mein bane to documentation ke liye.

### Har Haalat Ka JSON (P0R-03)

Akela jadwal; [04](04-api-contracts.md) isi ka hawala deta hai. "Zero" ka matlab `summary` ki saari gintiyan 0 aur `exit_code` neeche wala.

| Haalat | stdout | `profile` | `masked` | `summary` | `documents` | `run_error` | Exit |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R1 clap error | Khaali (JSON nahin); stderr par clap | — | — | — | — | — | 2 |
| Panic (kisi bhi marhale par) | Khaali (aadha JSON nahin); stderr par generic line | — | — | — | — | — | 3 |
| OS ne process roka (stack, OOM, signal) | Kuch bhi, adhoora mumkin | — | — | — | — | — | OS ka, kabhi 0 nahin |
| R2 `--profile` nahin | Ek object | `{ id: null, version: null, rules: null }` | `true` | Zero, exit 2 | `[]` | `BAD_ARGUMENT` | 2 |
| R2 anjaana profile | Ek object | `{ id: <diya>, version: <diya ya null>, rules: null }` | `true` | Zero, exit 2 | `[]` | `BAD_ARGUMENT` | 2 |
| R3 maloom unsupported | Ek object | `{ id, version: <diya ya null>, rules: null }` | `true` | Zero, exit 4 | `[]` | `NOT_SUPPORTED` | 4 |
| R4 values ki ijazat nahin (P0-03 se) | Ek object | `{ id, version, rules: null }` | `true` (koi value ya raasta nahin dikhaya) | Zero, exit 2 | `[]` | `SHOW_VALUES_NOT_ALLOWED` | 2 |
| R5 `-` do dafa | Ek object | `{ id, version, rules: null }` | `true` | Zero, exit 2 | `[]` | `BAD_ARGUMENT` | 2 |
| R6 rules load fail | Ek object | `{ id, version, rules: null }` | `true` | Zero, exit 5 | `[]` | `RULES_MISSING`/`CORRUPT`/`MISMATCH` | 5 |
| R7 ke baad (aam run) | Ek object | Poora, `rules` bhara | `true`, ya `false` (`--show-values` ki ijazat) | Documents se | Har entry | `null` | Sab se bura document code |

R2–R6 ka `message` hamara template; us mein user ka raasta ya cache folder ka naam nahin.

### rules list JSON

```json
{
  "schema_version": "0",
  "tool": { "name": "ispan", "version": "0.0.11" },
  "cache_dir": "/home/me/.cache/…",
  "profiles": [
    { "id": "peppol", "version": "3.0.22", "status": "READY",
      "rules": { "release": "3.0.22", "sources": ["…upar wali do entries…"], "stylesheets": ["…upar wali do entries…"] }, "reason": null },
    { "id": "peppol", "version": "3.1.0", "status": "UNSUPPORTED", "rules": null, "reason": "engine cannot load PEPPOL-COMMON-R058 (format-integer)" }
  ],
  "run_error": null
}
```

- `status`: `READY`, `MISSING`, `INVALID`, `UNSUPPORTED`. `READY` par `rules` bilkul `check` ke `profile.rules` jaisa (poori lists); baqi par `null`.
- `reason`: `READY` par `null`; `MISSING` par hamesha `"not fetched; run: ispan rules fetch <id>"`; `INVALID` par hamara template `"rules cache is damaged; run: ispan rules fetch <id>"` (engine ka matn nahin); `UNSUPPORTED` par profiles.toml ki wajah.
- Cache folder tay na ho sake (`RuleSetCache::new()` fail): `cache_dir` = `null`, `profiles` = `[]`, `run_error` = `{ "code": "RULES_MISSING", "message": "rules cache folder could not be determined; set ISPAN_RULES_DIR" }`, exit 5.
- `cache_dir` user ki apni machine ka raasta hai, invoice ka nahin; masking ke bahar.

## rules-pack/profiles.toml

```toml
schema = 1

[[profile]]
id = "peppol"
version = "3.0.22"
default = true                       # "peppol" = "peppol@3.0.22"
engine = "einvoice-validator"
engine_version = "0.4.0"
engine_rule_set = "peppol-bis-billing-ubl"
documents = ["UBL_INVOICE"]
mandatory_from = "2026-12-14"
explanations = "explanations/peppol-3.0.22.toml"
bt_map = "bt-map/peppol-3.0.22.toml"

[[unsupported]]
id = "peppol"
version = "3.1.0"
reason = "engine cannot load PEPPOL-COMMON-R058 (format-integer)"

[[unsupported]]
id = "xrechnung"
version = "*"
reason = "not in this version"

[[unsupported]]
id = "en16931"
version = "*"
reason = "not in this version"
```

- Yeh jaanch `core` ka test hai (`core/src/engine/einvoice.rs`, `catalogue_and_version_guard`), `rules-pack` ka nahin, kyunke data crate engine par depend nahin kar sakta: `engine_version` = `einvoice_validator::VERSION`, aur engine ka `fetched_rule_set(engine_rule_set).version()` = `version`; na mile to test fail (aur runtime par `RULES_MISMATCH`, golden `r6-mismatch.json`).
- `version = "*"` = us id ka har version unsupported.

## rules-pack/explanations/peppol-3.0.22.toml

Matn Claude likhta hai (P0-04a), Apache-2.0, English. Rule ka asal Schematron matn copy nahin; apni zaban. Pehla round 2026-12-15 (22 rules, [Claude ki report](../reports/claude-p0-04a-explanations-2026-12-15.md)).

```toml
schema = 1
profile = "peppol"
version = "3.0.22"

[rule."PEPPOL-EN16931-R001"]
stylesheet = "PEPPOL-EN16931-UBL"
title = "Business process (BT-23) is missing"
why = "Peppol needs the process ID to route the invoice."
fix = "Set cbc:ProfileID to urn:fdc:peppol.eu:2017:poacc:billing:01:1.0, the Peppol BIS Billing 3.0 process ID."
reviewed = "2026-12-15"
```

### Contract (P0-04 loader isi par, 2026-12-15)

| Cheez | Qaida | Na mile to |
| --- | --- | --- |
| Upar ke keys | Sirf `schema`, `profile`, `version`, `rule`. `schema` = 1 | Load fail |
| `profile`, `version` | `profiles.toml` ki usi profile se bilkul milen | Load fail |
| `[rule."<ID>"]` | Engine ki rule ID bilkul waisi (bade harf, `-` samet). Ek ID ek dafa (TOML parser duplicate par khud fail kare; loader is par bharosa na kare, apna test rakhe) | Load fail |
| Fields | Har entry mein bilkul yeh paanch: `stylesheet`, `title`, `why`, `fix`, `reviewed`. Koi aur field (`deny_unknown_fields`) ya koi kam | Load fail |
| `stylesheet` | `checks[].name` jaisa naam: `CEN-EN16931-UBL` ya `PEPPOL-EN16931-UBL`. Rule isi stylesheet ki ho | Load fail (naam); `coverage` fail (galat stylesheet) |
| `title`, `why`, `fix` | Khaali nahin, ek line, aage peeche space nahin, sirf ASCII. Had: `title` 80, `why` 200, `fix` 200 characters | Load fail |
| `reviewed` | `YYYY-MM-DD` | Load fail |
| Matn mein BT/BG | Jo `BT-n`/`BG-n` matn mein likha, woh us rule ki bt-map list mein bhi ho | `coverage` fail |

- **Load fail ka matlab:** dono files `include_str!` se binary mein hain, is liye `cargo test` (rules-pack ka test asal shipped files par) hi pehla pehra hai aur ghalat file merge nahin hoti. Runtime par loader ek dafa parse kare; agar phir bhi fail ho (sirf build ki ghalti) to yeh bug hai: koi wazahat aadhi nahin lagti, process panic ke raaste par jata hai (exit 3, stderr par sirf generic line, [04](04-api-contracts.md)); koi naya error code nahin. Loader ka function `&str` lega taa-ke tests ghalat files se bhi chal saken.
- **Jorna (P0-04):** finding ka `rule_id` file mein ho to `explanation` = `{ "title", "why", "fix" }` (sirf yeh teen JSON mein; `stylesheet` aur `reviewed` JSON mein nahin). Mel sirf rule ID se, darje se nahin. `rule_id` `null` ho to kabhi wazahat nahin. Wazahat hamara matn hai, masking se bahar ([03](03-security-architecture.md#masking)); is mein invoice ki koi value nahin hoti.
- **Fix sirf ishara:** InvoiceSpan invoice kabhi nahin badalta. Fix mein bataya element ya standard qeemat (maslan Peppol process ID) ho sakti hai, kisi invoice ki apni value nahin.
- **`summary.explained_findings`:** un findings ki ginti jin ka `explanation` `null` nahin (P0-02 se gintii ka hisaab wahi).

## rules-pack/bt-map/peppol-3.0.22.toml

```toml
schema = 1
profile = "peppol"
version = "3.0.22"

[rule]
"PEPPOL-EN16931-R001" = ["BT-23"]
"PEPPOL-EN16931-R008" = []
```

Report ka `bt` **sirf** is map se; map mein ID nahin to `bt: []`, chahe wazahat ho ya na ho. P0 mein map sirf wazahat wale rules ka (Claude, P0-04a).

| Cheez | Qaida | Na mile to |
| --- | --- | --- |
| Upar ke keys | Sirf `schema` (= 1), `profile`, `version`, `rule`; `profile`/`version` explanations file jaise | Load fail |
| Qeemat | EN 16931 ka business term `BT-n` ya business group `BG-n` (regex `^B[TG]-[1-9][0-9]*$`); list mein duplicate nahin; khaali list jaiz (rule kisi ek field ka nahin, maslan khaali element) | Load fail |
| Tarteeb | Pehli entry woh field jise rule jaanchta hai; JSON aur text mein list isi tarteeb se | — |
| Keys | P0 mein explanations file aur bt-map ke keys bilkul ek jaise | Load fail |
| Asal | Har entry ya to Peppol 3.0.22 ki syntax binding (`structure/syntax`) us rule ke saath jorti hai, ya rule ka apna message use naam se leta hai | `coverage` fail |

- JSON aur text mein field ka naam `bt` hi rahega (schema v0); `BG-n` bhi isi list mein aata hai.
- Text report mein BT ki jagah list comma se juri: `BT-112,BT-109,BT-110`; khaali list par khaali ([05](05-ui-design-system.md)).

## V1 (Phase 1) Ki Tabdeeliyan

`Proposed (S-1)`, Claude 2026-12-17. Upar ka v0 contract P0 ka record hai; V1 ka code isi hisse par.

### profiles.toml (schema 2)

```toml
schema = 2

[[profile]]
id = "peppol"
version = "3.0.22"
engine = "einvoice-validator"
engine_version = "0.4.0"
engine_rule_set = "peppol-bis-billing-ubl"
documents = ["UBL_INVOICE", "UBL_CREDIT_NOTE"]
stylesheets = ["CEN-EN16931-UBL", "PEPPOL-EN16931-UBL"]
mandatory_from = "2026-12-14"
explanations = "explanations/peppol-3.0.22.toml"
bt_map = "bt-map/peppol-3.0.22.toml"

[[profile]]
id = "xrechnung"
version = "3.0.2"
engine = "einvoice-validator"
engine_version = "0.4.0"
engine_rule_set = "xrechnung-ubl"
documents = ["UBL_INVOICE", "UBL_CREDIT_NOTE"]
stylesheets = ["EN16931-UBL", "XRechnung-UBL"]
mandatory_from = "2024-02-01"
explanations = "explanations/xrechnung-3.0.2.toml"
bt_map = "bt-map/xrechnung-3.0.2.toml"

[[unsupported]]          # S-2 ke hal tak; phir upar jaisi [[profile]] entry (mandatory_from = "2027-02-22")
id = "peppol"
version = "3.1.0"
reason = "engine cannot load PEPPOL-COMMON-R058 (format-integer)"

[[unsupported]]
id = "en16931"
version = "*"
reason = "not in this version"
```

- `default = true` hat gaya; default version `mandatory_from` se (BR-16). `mandatory_from` ki tareekh Codex official source se lagaye aur report mein source likhe (XRechnung 3.0.x ki tareekh: KoSIT/xeinkauf; yahan `2024-02-01` sirf misaal, `Andaza`).
- `stylesheets`: mutawaqqa naam; wazahat file ki `stylesheet` inhi mein se ho (load fail warna). `core` ka test: yeh list engine ke manifest (aur scenario) ki stylesheets se bilkul mile, aur `engine_rule_set` ka version = `version`.
- Ek profile id ke kai versions; `id@version` har jagah unique.

### JSON report schema v1

`schema_version: "1"`. v0 ke sab fields aur maane wahi; sirf yeh jorhe (sab hamesha maujood, `null` jahan likha). Golden files P1-01 mein v1 par.

| Field | Qeemat |
| --- | --- |
| `profile.default_used` | `true` jab user ne `@version` nahin diya aur date se chuna; warna `false` |
| `profile.notice` | `null`, ya hamara template jab default lazmi version unsupported tha aur pichla chuna gaya (BR-16) |
| `compare_profile` | `null`; `--compare` par `{ id, version, rules, status }`, `status`: `LOADED` ya `UNSUPPORTED` (rules `null`) |
| `documents[].scenario` | XRechnung: engine ka chuna scenario ka naam; baqi aur `NO_SCENARIO` par `null` |
| `documents[].compare` | `null`; `--compare` par `{ verdict, checks, findings, error, new_fatal, resolved_fatal, warning_to_fatal, fatal_to_warning }`. Pehle chaar fields document jaise (findings masked, wazahat compare version ki file se); chaaron lists rule IDs, sorted, bina duplicate. Document D1–D5 par ruka ho to `compare` mein wahi verdict aur error, lists khaali |
| `summary.compare` | `null`; `--compare` par `{ pass, fail, incomplete, unsupported, input_error, new_fatal, documents_with_new_fatal }` |
| `summary.exit_code` | BR-14: `--fail-on-next` na ho to sirf asal verdicts se |

- **Naye codes:** document `NO_SCENARIO` (verdict `FAIL`, BR-15). Compare ke argument masle `BAD_ARGUMENT` (alag id, wahi version, ya koi agla version nahin).
- **`rules list` v1:** har row mein `default` (`true`/`false`, aaj ki date se) aur `mandatory_from` jorhe.
- **Text:** [05](05-ui-design-system.md#v1-compare-report-pg-03).

### Wazahat aur BT map (V1)

- File har supported profile-version ki: `explanations/<id>-<version>.toml` aur `bt-map/<id>-<version>.toml`, upar wala contract bilkul wahi, sirf `stylesheet` ab us profile ki `stylesheets` list se (XRechnung: `EN16931-UBL` ya `XRechnung-UBL`).
- **Coverage (V1):** har profile-version ke liye `coverage` job official source se: Peppol (pinned archive ke `rules/sch/*.sch`), XRechnung (KoSIT configuration zip ki XSL aur XRechnung Schematron 2.6.0 source). Har ID usi stylesheet mein `fatal` (scenario ke baghair default flag), har BT binding ya message se (XRechnung mein CEN ki syntax binding EN 16931 UBL ki). Ginti print: `<id>@<version>: explained X of Y fatal IDs`. Phase 1 ka Done: har supported profile par X = Y (P1-09 audit).
- Ek ID ka matn profiles mein alag ho sakta hai (rule ka matn version mein badla ho); jahan rule wahi hai, Claude ek jaisa matn rakhe.

## Memory Ki Types (core)

`RunReport { schema_version, tool, engine, profile, masked, summary, documents, run_error }`, `DocumentReport { input, kind, path, document_type, verdict, checks, findings, error }`, `Check { name, kind, sha256, status }`, `Finding { source, rule_id, severity, stylesheet, location, line, column, bt, message, explanation }`. Yahi serde se JSON; text render bhi inhi se. Engine ki raw types sirf `core/src/engine/` ke andar.
