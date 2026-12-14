Document Status: Draft (P0, 2026-12-14; gap-finder P0G-03/05/08 aur dobara jaanch P0R-01/03/05/07 aur P0S-01/04 ke baad).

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
- **Jaanch ka tareeqa:** naya tool nahin. `RunReport` serde types hain; Codex har haalat ka golden JSON (`cli/tests/golden/*.json`) rakhe aur test exact milaye (version jaise badalne wale fields normalize kar ke). Summary ka hisaab test mein documents se dobara gina jaye. Jahan stdout khaali hona chahiye (R1, panic) wahan test khaali-pan milaye, JSON parse na kare. `report-v0.schema.json` sirf documentation ke liye, P0 mein machine jaanch nahin (D-03 se bahar tool nahin).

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

- Load par `rules-pack` test: `engine_version` = `einvoice_validator::VERSION`, aur engine ka `fetched_rule_set(engine_rule_set).version()` = `version`; na mile to build/test fail (aur runtime par `RULES_MISMATCH`).
- `version = "*"` = us id ka har version unsupported.

## rules-pack/explanations/peppol-3.0.22.toml

Matn Claude likhta hai (P0-04a), Apache-2.0, English. Rule ka asal Schematron matn copy nahin; apni zaban.

```toml
schema = 1
profile = "peppol"
version = "3.0.22"

[rule."PEPPOL-EN16931-R001"]
title = "Business process (BT-23) is missing"
why = "Peppol needs the process ID to route the invoice."
fix = "Set cbc:ProfileID to the Peppol BIS Billing 3.0 process ID."
reviewed = "2026-12-14"
```

Qaiday: ek ID ek dafa (duplicate par load fail); file ka `profile`/`version` profiles.toml se mile; `title`, `why`, `fix` khaali nahin; har ID asal rule set mein (conformance job, rules fetch ke baad).

## rules-pack/bt-map/peppol-3.0.22.toml

```toml
schema = 1
[rule]
"PEPPOL-EN16931-R001" = ["BT-23"]
```

Report ka `bt` **sirf** is map se; map mein ID nahin to `bt: []`, chahe wazahat ho ya na ho. P0 mein map sirf wazahat wale rules ka (Claude, P0-04a).

## Memory Ki Types (core)

`RunReport { schema_version, tool, engine, profile, masked, summary, documents, run_error }`, `DocumentReport { input, kind, path, document_type, verdict, checks, findings, error }`, `Check { name, kind, sha256, status }`, `Finding { source, rule_id, severity, stylesheet, location, line, column, bt, message, explanation }`. Yahi serde se JSON; text render bhi inhi se. Engine ki raw types sirf `core/src/engine/` ke andar.
