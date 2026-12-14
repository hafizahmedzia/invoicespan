Document Status: Draft (P0, 2026-12-14). V1 mein network API nahin; yeh `ispan` CLI aur `invoicespan-core` library ka contract hai. Hosted API baad ke phase mein, `api/` folder mein.

# CLI Contract (P0)

## Commands

```text
ispan check <PATH>... --profile <ID[@VERSION]> [--format text|json] [--show-values] [--no-color]
ispan rules fetch <ID> [--from-dir <DIR>]
ispan rules list [--format text|json]
ispan --version
ispan --help
```

| Command | Kaam | Network |
| --- | --- | --- |
| `check` | Har `PATH` (file, folder ki `*.xml`, ya `-` stdin) check; report stdout par | Kabhi nahin |
| `rules fetch peppol` | Profile ke rules download, hash check, cache mein | Haan (ya `--from-dir`) |
| `rules list` | Har profile: version, cache ki haalat (`ready`/`missing`), cache ka folder | Nahin |
| `--version` | `ispan <ver> (einvoice-validator <ver>)` | Nahin |

- `--profile`: `peppol` (= default version 3.0.22) ya `peppol@3.0.22`. Lazmi (D-04).
- `--format`: default `text`. JSON hamesha stdout par aur sirf JSON (koi aur line nahin).
- `--no-color`, aur `NO_COLOR` env ya stdout terminal na ho to rang nahin.
- Env: `ISPAN_RULES_DIR` (cache folder), `CI` (`--show-values` rok), `NO_COLOR`.
- Ek se zyada `PATH` aur folder mila sakte hain; tarteeb user ki di hui, folder ke andar naam ke hisaab se.

## Exit Codes

[ADR-003](../decisions/ADR-003-v1-hadein.md) se, `Approved`:

| Code | Kab |
| --- | --- |
| 0 | Sab documents `PASS` (warnings samet); `rules fetch`/`list` kamyab |
| 1 | Kam az kam ek `FAIL`, aur is se bura kuch nahin |
| 2 | `INPUT_ERROR`, ghalat argument, `--profile` nahin, anjaana profile, khaali folder, `--show-values` CI mein |
| 3 | `INCOMPLETE` ya engine failure, panic |
| 4 | `UNSUPPORTED` (profile version, document type) |
| 5 | Rules nahin, hash ghalat, cache kharab, fetch fail |

Batch: 5 > 4 > 3 > 2 > 1 > 0. clap ka apna parse error bhi 2 (clap ka default 2 hai; `--help`/`--version` 0).

## Text Report (PG-01)

```text
samples/inv-001.xml  FAIL  (2 fatal, 1 warning)
  FATAL  PEPPOL-EN16931-R001  BT-23  /Invoice
         Business process (BT-23) is missing
         Why: Peppol needs the process ID to route the invoice.
         Fix: Set cbc:ProfileID to the Peppol BIS Billing 3.0 process ID.
  FATAL  BR-CO-15  BT-112  /Invoice/cac:LegalMonetaryTotal
         Rule text: [BR-CO-15]-Invoice total amount with VAT (BT-112) = … (no explanation yet)
  WARN   PEPPOL-EN16931-R005  …
samples/inv-002.xml  PASS
samples/cn-001.xml   UNSUPPORTED  (UBL Credit Note is not supported in this version)

3 documents: 1 pass, 1 fail, 1 unsupported. 1 of 3 findings explained.
Profile peppol 3.0.22 · rules sha256 <short> · einvoice-validator 0.4.0 · values masked
Exit code 4
```

Tafseeli qaiday: [05-ui-design-system](05-ui-design-system.md).

## JSON Report (PG-02)

Schema v0: [02-data-model](02-data-model.md#json-report-schema-v0).

## Library API (`invoicespan-core`, P0)

```rust
pub struct CheckRequest<'a> { pub profile: ProfileRef, pub inputs: Vec<Input<'a>>, pub show_values: bool }
pub enum Input<'a> { File(PathBuf), Dir(PathBuf), Bytes { name: String, data: &'a [u8] } }
pub fn load_engine(profile: &ProfileRef, rules_dir: Option<&Path>) -> Result<Box<dyn ValidationEngine>, RunError>;
pub fn check(engine: &dyn ValidationEngine, req: &CheckRequest) -> RunReport;   // panic nahin, hamesha report
pub fn render_text(report: &RunReport, color: bool) -> String;
pub fn render_json(report: &RunReport) -> String;
pub fn fetch_rules(profile: &ProfileRef, rules_dir: Option<&Path>, from_dir: Option<&Path>) -> Result<RulesInfo, RunError>;
impl RunReport { pub fn exit_code(&self) -> u8 }
```

Naam rehnumai hain; Codex behtar naam rakh sakta hai, lekin `cli` sirf in public functions se baat kare aur report ki shakal yahi rahe. Library ka public API P0 mein stable nahin (`0.0.x`).

## Version Compare Aur Support Report

P0 mein nahin. V1 mein `--compare <VERSION>`, `--fail-on-next` aur `--support-report` ([product design](../prd/00-product-design.md) section 7); options ke pakke naam Phase 1 architecture mein (GF-07).
