Document Status: Draft (P0, 2026-12-14; gap-finder P0G-03/05/08 ke baad).

# Data Model (P0)

Koi database nahin. Teen cheezein: memory ki types, JSON output (schema v0) aur `rules-pack` ki TOML files. Invoice kahin save nahin hoti.

## Rules Ki Pehchan (P0G-03)

- **Akela authority:** `einvoice-validator` 0.4.0 ke pins aur catalogue (`FetchedRuleSet`: `version()`, `sources()` har source ka `what`, `file`, `url`, `algorithm`, `digest`). InvoiceSpan khud koi rules hash nahin likhta aur na banata. `rules-pack/profiles.toml` mein hash nahin.
- Report ka `profile.rules` object engine se aata hai: release version, aur har source ki pehchan alag (Peppol release archive, ISO skeleton, aur jo bhi engine apne catalogue mein deta hai). Engine chalne wali compiled stylesheets ke digests bhi deta ho to `stylesheets` mein; na de to field khaali array aur Codex P0-02 ki report mein likhe.
- Text report mein sirf ek line: `rules peppol 3.0.22 (archive sha256 0bec0d84c444)`, yani **release archive** ke digest ke pehle 12 characters; poori list JSON mein.
- Pack `Missing`/`Invalid`/mismatch ho to `profile.rules` = `null`; koi hash ghara nahin jata.
- BR-12 ab: "rules ka version aur hash engine ke pins se; doosra qabool nahin" (owner tasdeeq, [handoff](../repo-map/handoff.md)).

## JSON Report (schema v0)

`ispan check --format json`: R1 ke ilawa har haalat mein stdout par ek object ([04](04-api-contracts.md#nateeja-ka-silsila-exit-code-kaise-tay-hota-hai)). Field naam `snake_case`, enum values `UPPER_SNAKE`. Neeche wale sab fields **hamesha maujood** (value `null` ho sakti hai jahan likha). Naya field jorna theek; naam badalna ya hatana `schema_version` barhata hai.

```json
{
  "schema_version": "0",
  "tool": { "name": "ispan", "version": "0.0.10" },
  "engine": { "name": "einvoice-validator", "version": "0.4.0" },
  "profile": {
    "id": "peppol",
    "version": "3.0.22",
    "rules": {
      "release": "3.0.22",
      "sources": [
        { "what": "Peppol BIS Billing 3.0.22 release archive", "file": "…", "sha256": "0bec0d84c444…" },
        { "what": "ISO Schematron skeleton", "file": "…", "sha256": "f87dbacccf4a…" }
      ],
      "stylesheets": []
    }
  },
  "masked": true,
  "summary": {
    "entries": 3, "pass": 1, "fail": 1, "incomplete": 0, "unsupported": 1, "input_error": 0,
    "findings": 2, "explained_findings": 1, "exit_code": 4
  },
  "documents": [
    {
      "kind": "FILE", "path": "samples/inv-001.xml", "document_type": "UBL_INVOICE", "verdict": "FAIL",
      "findings": [
        { "source": "SCHEMATRON", "rule_id": "PEPPOL-EN16931-R001", "severity": "FATAL", "stylesheet": "peppol",
          "location": "/Invoice", "line": null, "column": null, "bt": ["BT-23"],
          "message": "Business process MUST be provided.",
          "explanation": { "title": "Business process (BT-23) is missing", "why": "…", "fix": "…" } },
        { "source": "SCHEMA", "rule_id": null, "severity": "FATAL", "stylesheet": "schema",
          "location": "cbc:IssueDate", "line": 12, "column": 5, "bt": [],
          "message": "Schema error (invalid value) in element cbc:IssueDate", "explanation": null }
      ],
      "not_run": [], "error": null
    },
    { "kind": "FILE", "path": "samples/inv-002.xml", "document_type": "UBL_INVOICE", "verdict": "PASS",
      "findings": [], "not_run": [], "error": null },
    { "kind": "FILE", "path": "samples/cn-001.xml", "document_type": "UBL_CREDIT_NOTE", "verdict": "UNSUPPORTED",
      "findings": [], "not_run": [], "error": { "code": "NOT_SUPPORTED", "message": "UBL Credit Note is not supported in this version" } }
  ],
  "run_error": null
}
```

### Fields

| Field | Qeemat |
| --- | --- |
| `profile` | Run R2 se aage na gaya to `{ "id": <jo diya>, "version": null, "rules": null }`; profile na diya ho to `id` bhi `null` |
| `masked` | `false` sirf `--show-values` par |
| `summary` | Sirf `documents` se gin kar banta hai; `entries` = `documents` ki ginti; `findings` aur `explained_findings` sab entries ka jor; `exit_code` = process ka exit code |
| `documents[].kind` | `FILE`, `STDIN`, `FOLDER` (folder sirf `EMPTY_INPUT`/`READ_FAILED` ki entry ke liye) |
| `documents[].path` | User ka diya raasta (masking ke saath, [03](03-security-architecture.md#masking)); stdin `"<stdin>"` |
| `document_type` | `UBL_INVOICE`, `UBL_CREDIT_NOTE`, `CII`, `UNKNOWN`, ya `null` (D1–D4 par, aur folder) |
| `verdict` | `PASS`, `FAIL`, `INCOMPLETE`, `UNSUPPORTED`, `INPUT_ERROR` |
| `findings[].source` | `SCHEMATRON` ya `SCHEMA` |
| `findings[].rule_id` | Engine ki ID; engine ID na de to `null` (wazahat aur BT phir khaali; ID kabhi ghari nahin jati) |
| `findings[].location` | Schematron: engine ka XPath ya `null`; schema: element ka naam ya `null` |
| `findings[].line`, `column` | Schema errors par engine se, warna `null` |
| `findings[].message` | Masked ([03](03-security-architecture.md#masking)); schema error ka asal matn masked mode mein kabhi nahin |
| `findings[].explanation` | `null` jab wazahat nahin |
| `not_run[]` | `{ "name": "<stylesheet ya schema>", "reason": "FAILED" | "NOT_RUN" }` |
| `error` | Document: `PASS`/`FAIL` par `null`; warna `{ "code", "message" }` |
| `run_error` | Run ruka (R2–R6) to `{ "code", "message" }` aur `documents` = `[]`; warna `null` |

- `message` hamesha hamare template se ya masked engine matn se; parser ke apne error ka matn kabhi nahin.
- **Error codes (P0):** run: `BAD_ARGUMENT`, `NOT_SUPPORTED`, `SHOW_VALUES_NOT_ALLOWED`, `RULES_MISSING`, `RULES_CORRUPT`, `RULES_MISMATCH`. Document: `READ_FAILED`, `TOO_LARGE`, `UNSUPPORTED_ENCODING`, `DOCTYPE_NOT_ALLOWED`, `NOT_XML`, `TOO_DEEP`, `NOT_SUPPORTED`, `ENGINE_FAILED`, `INCOMPLETE`, `EMPTY_INPUT`. Fetch (sirf exit code aur stderr): `FETCH_FAILED`. Har code ka kam az kam ek test (Codex P0-02).
- **Jaanch ka tareeqa:** naya tool nahin. `RunReport` serde types hain; Codex har haalat ka golden JSON (`cli/tests/golden/*.json`) rakhe aur test exact milaye (version jaise badalne wale fields normalize kar ke). Summary ka hisaab test mein documents se dobara gina jaye. `report-v0.schema.json` sirf documentation ke liye, P0 mein machine jaanch nahin (D-03 se bahar tool nahin).

### rules list JSON

```json
{
  "schema_version": "0",
  "tool": { "name": "ispan", "version": "0.0.10" },
  "cache_dir": "/home/me/.cache/…",
  "profiles": [
    { "id": "peppol", "version": "3.0.22", "status": "READY", "rules": { "release": "3.0.22", "sources": [], "stylesheets": [] }, "reason": null },
    { "id": "peppol", "version": "3.1.0", "status": "UNSUPPORTED", "rules": null, "reason": "engine cannot load PEPPOL-COMMON-R058 (format-integer)" }
  ],
  "run_error": null
}
```

`status`: `READY`, `MISSING`, `INVALID`, `UNSUPPORTED`. Cache folder tay na ho to `profiles` = `[]`, `run_error` `RULES_MISSING`, exit 5.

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

`RunReport { schema_version, tool, engine, profile, masked, summary, documents, run_error }`, `DocumentReport { kind, path, document_type, verdict, findings, not_run, error }`, `Finding { source, rule_id, severity, stylesheet, location, line, column, bt, message, explanation }`. Yahi serde se JSON; text render bhi inhi se. Engine ki raw types sirf `core/src/engine/` ke andar.
