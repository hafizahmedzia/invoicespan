Document Status: Draft (P0, 2026-12-14).

# Data Model (P0)

Koi database nahin. Teen cheezein: memory ki types, JSON report (schema v0) aur `rules-pack` ki TOML files. Invoice kahin save nahin hoti.

## JSON Report (schema v0)

`ispan check --format json` stdout par ek JSON object. Field naam `snake_case`, enum values `UPPER_SNAKE`. Naya field jorna theek; naam badalna ya hatana `schema_version` barhata hai.

```json
{
  "schema_version": "0",
  "tool": { "name": "ispan", "version": "0.0.8" },
  "engine": { "name": "einvoice-validator", "version": "0.4.0" },
  "profile": { "id": "peppol", "version": "3.0.22", "rules_sha256": "<engine pin se>" },
  "masked": true,
  "summary": {
    "documents": 3, "pass": 1, "fail": 1, "incomplete": 0,
    "unsupported": 1, "input_error": 0, "exit_code": 4,
    "explained_findings": 2, "findings": 3
  },
  "documents": [
    {
      "path": "samples/inv-001.xml",
      "document_type": "UBL_INVOICE",
      "verdict": "FAIL",
      "findings": [
        {
          "rule_id": "PEPPOL-EN16931-R001",
          "severity": "FATAL",
          "stylesheet": "peppol",
          "location": "/Invoice",
          "bt": ["BT-23"],
          "message": "Business process MUST be provided.",
          "explanation": {
            "title": "Business process (BT-23) is missing",
            "why": "…",
            "fix": "…"
          }
        }
      ],
      "not_run": [],
      "error": null
    }
  ],
  "run_error": null
}
```

- `verdict`: `PASS` | `FAIL` | `INCOMPLETE` | `UNSUPPORTED` | `INPUT_ERROR` ([03-business-rules](../prd/03-business-rules-state-machines.md)).
- `document_type`: `UBL_INVOICE` | `UBL_CREDIT_NOTE` | `CII` | `UNKNOWN`.
- `severity`: `FATAL` | `WARNING`.
- `explanation`: wazahat na ho to `null`; text report mein "no explanation yet" aur asal message.
- `error` (document) aur `run_error` (poora run, maslan rules nahin): `{ "code": "RULES_MISSING", "message": "…" }` ya `null`. Message mein invoice ki values nahin.
- `run_error` ho to `documents` khaali aur `summary.exit_code` 5.
- `path` user ka diya hua raasta; stdin ke liye `"<stdin>"`.
- `masked: false` sirf `--show-values` par.
- Error codes (P0): `RULES_MISSING`, `RULES_MISMATCH`, `RULES_CORRUPT`, `FETCH_FAILED`, `NOT_XML`, `TOO_LARGE`, `TOO_DEEP`, `READ_FAILED`, `ENGINE_FAILED`, `NOT_SUPPORTED`, `BAD_ARGUMENT`, `EMPTY_INPUT`.
- Codex P0-02 mein `core/tests/fixtures/report-v0.schema.json` (JSON Schema) banaye aur har JSON output test us se check ho.

## rules-pack/profiles.toml

```toml
schema = 1

[[profile]]
id = "peppol"              # --profile peppol
version = "3.0.22"         # --profile peppol@3.0.22
default = true             # alias "peppol" isi version par
engine = "einvoice-validator"
engine_rule_set = "peppol-bis-billing-ubl"
documents = ["UBL_INVOICE"]          # P0; CreditNote → UNSUPPORTED
mandatory_from = "2026-12-14"
source = "https://github.com/OpenPEPPOL/peppol-bis-invoice-3/tree/3.0.22"
explanations = "explanations/peppol-3.0.22.toml"
bt_map = "bt-map/peppol-3.0.22.toml"

[[unsupported]]
id = "peppol"
version = "3.1.0"
reason = "engine cannot load PEPPOL-COMMON-R058 (format-integer)"
```

`[[unsupported]]` wale versions `--profile peppol@3.1.0` par saaf `UNSUPPORTED` (exit 4) aur wajah dete hain. Anjaana profile → exit 2 aur supported list.

## rules-pack/explanations/peppol-3.0.22.toml

Matn Claude likhta hai (P0-04a), Apache-2.0, English. Rule ka asal Schematron text yahan copy nahin hota (license); sirf hamari apni zaban.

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

- Har key ek asal rule ID; `rules-pack` ka test check kare ke ID rule set mein hai (conformance job, rules fetch ke baad) aur `title`, `why`, `fix` khaali nahin.
- Fix sirf ishara; invoice badalne ka code nahin.

## rules-pack/bt-map/peppol-3.0.22.toml

Rule ID → BT fields; wazahat na ho tab bhi field dikhe.

```toml
schema = 1
[rule]
"PEPPOL-EN16931-R001" = ["BT-23"]
```

P0 mein map sirf un rules ka jin ki wazahat hai (Claude P0-04a mein saath bharega); baqi `bt: []`.

## Memory Ki Types (core)

`RunReport { tool, engine, profile, masked, summary, documents, run_error }`, `DocumentReport { path, document_type, verdict, findings, not_run, error }`, `Finding { rule_id, severity, stylesheet, location, bt, message, explanation }`. Yahi serde ke saath JSON banti hain; text render bhi inhi se. Engine ki `RawFinding` sirf `core` ke andar.
