Document Status: Draft (P0, 2026-12-14). Faisle [ADR-004](../decisions/ADR-004-p0-prototype.md) D-01 se D-08 `Candidate`; owner ki haan ke baad `Agreed`.

# System Architecture (P0)

P0: `ispan` CLI jo Peppol BIS 3.0.22 UBL Invoice check kare, saaf wazahat ke saath ([PRD](../prd/01-prd.md) section 3). Koi server, database ya network service nahin; network sirf `rules fetch`.

## Dhancha

```text
invoicespan/
├── Cargo.toml              # workspace: members = ["core", "cli", "rules-pack"]
├── Cargo.lock
├── rust-toolchain.toml
├── deny.toml               # cargo-deny: licenses, advisories
├── versions.lock.json
├── core/                   # crate invoicespan-core (lib)
│   └── src/
│       ├── lib.rs          # public API: check_document, CheckRequest, RunReport
│       ├── profile.rs      # ProfileRef, profile parse, support table
│       ├── engine/
│       │   ├── mod.rs      # ValidationEngine trait, EngineOutput, EngineError
│       │   └── einvoice.rs # adapter: einvoice-validator 0.4.0
│       ├── input.rs        # file, folder, stdin; size cap; document type
│       ├── verdict.rs      # Verdict, exit code, batch ka sab se bura
│       ├── mask.rs         # hassas values nikalna aur badalna
│       ├── explain.rs      # rule ID → wazahat (rules-pack se)
│       ├── report.rs       # RunReport, DocumentReport, Finding (serde)
│       └── render/
│           ├── text.rs
│           └── json.rs
├── cli/                    # crate invoicespan, bin "ispan"
│   ├── src/main.rs         # clap, panic hook, exit code
│   ├── src/commands/{check.rs,rules.rs}
│   └── tests/              # assert_cmd end-to-end
└── rules-pack/             # crate invoicespan-rules (data)
    ├── profiles.toml       # profiles, versions, engine rule set naam, lazmi tareekh
    ├── explanations/peppol-3.0.22.toml
    ├── bt-map/peppol-3.0.22.toml   # rule ID → BT fields (wazahat se alag)
    └── src/lib.rs          # include_str! se files, parse aur validate
```

Har file 700 lines se kam (Console Project Rules); `main.rs` sirf wiring.

## Crates Ka Rishta

`cli` → `core` → (`rules-pack`, `einvoice-validator`). `rules-pack` kisi par munhasir nahin (sirf `serde`, `toml`). `core` mein `std::process::exit`, `println!` ya clap nahin; output string/bytes lautata hai aur `cli` likhta hai.

## Engine Slot

`core/src/engine/mod.rs`:

```rust
pub trait ValidationEngine: Send + Sync {
    fn info(&self) -> EngineInfo;                       // naam, version
    fn supports(&self, profile: &ProfileRef, doc: DocumentKind) -> Support;
    fn validate(&self, profile: &ProfileRef, xml: &[u8]) -> Result<EngineOutput, EngineError>;
}

pub struct EngineInfo { pub name: &'static str, pub version: String }
pub enum Support { Yes, No { reason: String } }        // No → UNSUPPORTED (exit 4)
pub enum DocumentKind { UblInvoice, UblCreditNote, Cii, Unknown }

pub struct EngineOutput {
    pub rules: RulesInfo,                 // profile version, rules sha256
    pub schema_errors: Vec<RawFinding>,   // XSD
    pub findings: Vec<RawFinding>,        // Schematron
    pub completeness: Completeness,
}
pub enum Completeness { Complete, Incomplete { not_run: Vec<String> } }
pub struct RawFinding {
    pub rule_id: String, pub severity: Severity,       // Fatal | Warning
    pub stylesheet: String, pub location: String,     // XPath
    pub message: String,                              // rule ka asal matn (masking se guzrega)
}
pub enum EngineError {
    InputXml { line: Option<u32>, detail: String },   // exit 2
    InputLimit { detail: String },                    // exit 2 (depth, size)
    Rules { detail: String },                         // exit 5
    Engine { detail: String },                        // exit 3
}
```

- Trait mein invoice ka matn sirf `&[u8]` memory mein; koi path ya temp file nahin.
- `EngineError` ki `detail` mein invoice ki values nahin; adapter sirf engine ka error type/kind aur line number rakhe.
- Doosra engine (apna ya KoSIT testing ke liye) isi trait par; P0 mein sirf `EinvoiceEngine`.

### einvoice-validator Adapter (`engine/einvoice.rs`)

- Load: `RuleSetCache` (root: `ISPAN_RULES_DIR` ho to `RuleSetCache::at(dir)`, warna `RuleSetCache::new()`), `fetched_rule_set("peppol-bis-billing-ubl", Some(Syntax::Ubl))`; `version()` profile ke version (`3.0.22`) se na mile to `Rules` error (exit 5). `status()` ready na ho to `Rules` error aur `ispan rules fetch peppol` ka ishara.
- `Validator` ek dafa load, phir har document par reuse (Send + Sync).
- Validate: `validate_with(xml, ValidateOptions::new().fail_closed(true))`. `fail_closed(true)` taa-ke anjaane flag wali finding kabhi PASS na banne de (BR-01).
- Severity: `Fatal` → Fatal, `Warning` → Warning, `Other` (fail_closed ke baad nahin aana chahiye) → Fatal.
- Error mapping (variant par, kind par nahin):

| `einvoice_validator::Error` | `EngineError` | Exit |
| --- | --- | --- |
| `NotXml` | `InputXml` | 2 |
| `Limit` (document depth) | `InputLimit` | 2 |
| `Limit` (stylesheet stack/nesting) | `Engine` | 3 |
| `Io` (document parhte waqt; adapter tak nahi aana chahiye) | `InputXml` | 2 |
| `Bundle`, `Checksum`, `NotCached`, `Fetch`, `Io` (cache) | `Rules` | 5 |
| `Unsupported`, `OptionOutOfRange`, `Transform`, `Internal`, aur koi naya variant (`#[non_exhaustive]`) | `Engine` | 3 |

- Report se (`einvoice_validator::Report`): `schema_errors`, `stylesheets` (har stylesheet ki `findings` aur `failure`), `rule_set`, `no_scenario`.
  - `report.is_complete()` false (kisi stylesheet ki `failure`), ya chalne wali stylesheets ki ginti rule set ki ginti se kam → `Completeness::Incomplete`, `not_run` mein stylesheet ke naam. Verdict `INCOMPLETE` (exit 3), chahe fatal findings bhi hon; findings phir bhi report mein (BR-01, BR-06).
  - `no_scenario` (XRechnung jaise rule sets, P0 mein nahin) → `FAIL` ek alag finding ke saath.
  - Schema errors fatal findings hain (`stylesheet: "schema"`); sab mukammal aur schema error ho to `FAIL`.
  - Hamara verdict khud nikalo (BR-05); `report.verdict()` sirf test mein cross-check ke liye: `Valid` ho aur hamara `FAIL` ho, ya ulta, to test fail.
- Codex P0-02 mein report ke fields ka asal naam crate docs se le; yahan diye naam rehnumai hain.

## Rules Cache Aur Fetch

- `ispan rules fetch peppol` → `einvoice-validator` ka fetch (feature `fetch`): official source se download, pinned SHA-256, Rust mein Schematron compile, atomic install. Java nahin.
- `ISPAN_RULES_DIR` cache ka folder badalta hai (tests aur CI ke liye). `--from-dir <dir>` (P0, optional) pinned files local folder se (offline CI); hash phir bhi check.
- `check` kabhi network nahin chhoota.

## Input

- `ispan check <PATH>...`: file, folder (sirf `*.xml`, recursive nahin P0 mein, symlinks follow nahin), ya `-` (stdin).
- Har document max 20 MiB (`Candidate`); zyada → `INPUT_ERROR` (exit 2). Pura document memory mein parha jata hai, disk par copy nahin.
- Document type root element se (`Syntax::detect` jaisa, ya roxmltree ka root): UBL `Invoice` → check; `CreditNote`, CII, anjaana → `UNSUPPORTED`.
- Folder khaali (koi `.xml` nahin) → exit 2.

## Pipeline (ek document)

1. Bytes parho (size cap).
2. Document type → support check.
3. Hassas values ka set banao (mask.rs, roxmltree; parse fail ho to set khaali aur engine ka `NotXml` result maana jaye).
4. Engine validate.
5. Findings ko wazahat se jodo (explain.rs).
6. Masking: message, location aur har string field se set ki values `***`.
7. Verdict.

Run: har document ka report; summary; exit code = sab se bura (BR-06). Rules load na hon to koi document check nahin, run `RULES_ERROR` (exit 5).

## CI

`.github/workflows/ci.yml` (`development` aur PR par): `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`, gitleaks. Conformance job (alag, Peppol official tests pinned commit se download, D-07): `ispan rules fetch peppol`, phir official unit cases par ghalat PASS 0. Actions full SHA par pinned, `permissions: contents: read`.

`production` branch mein `.github/workflows/` jaye ya nahin, owner Release phase mein tay karein (AGENTS.md: production mein sirf code aur zaroori public files).
