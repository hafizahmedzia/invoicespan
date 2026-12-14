Document Status: Draft (P0, 2026-12-14; gap-finder P0G-01/03/06/08/11/18 ke baad). Faisle [ADR-004](../decisions/ADR-004-p0-prototype.md) D-01 se D-08 `Agreed` (owner, 2026-12-14).

# System Architecture (P0)

P0: `ispan` CLI jo Peppol BIS 3.0.22 UBL Invoice check kare, saaf wazahat ke saath ([PRD](../prd/01-prd.md) section 3). Koi server, database ya network service nahin; network sirf `rules fetch`.

## Dhancha

```text
invoicespan/
├── Cargo.toml              # workspace: members = ["core", "cli", "rules-pack"]; [profile.release] panic = "unwind"
├── Cargo.lock
├── rust-toolchain.toml
├── deny.toml               # cargo-deny: licenses (per-crate exceptions), advisories
├── clippy.toml             # disallowed-methods: disk par likhna
├── versions.lock.json
├── core/                   # crate invoicespan-core (lib)
│   ├── src/
│   │   ├── lib.rs          # public API (04-api-contracts "Library API")
│   │   ├── profile.rs      # profile parse, supported / maloom-unsupported / anjaana
│   │   ├── engine/
│   │   │   ├── mod.rs      # ValidationEngine trait, EngineOutput, EngineError
│   │   │   └── einvoice.rs # adapter: einvoice-validator 0.4.0 (akeli jagah jahan crate import ho)
│   │   ├── input.rs        # file, folder, stdin; had; D1–D5
│   │   ├── verdict.rs      # verdict, exit code, sab se bura
│   │   ├── mask.rs         # mask set aur badlao
│   │   ├── explain.rs      # rule ID → wazahat aur BT
│   │   ├── report.rs       # RunReport waghera (serde)
│   │   └── render/{text.rs,json.rs}
│   └── tests/
│       ├── fixtures/       # sirf farzi invoices
│       └── conformance.rs  # official unit tests (env ISPAN_CONFORMANCE_DIR ho tab)
├── cli/                    # crate invoicespan, bin "ispan"
│   ├── src/main.rs         # clap, catch_unwind, panic hook, exit code
│   ├── src/commands/{check.rs,rules.rs}
│   └── tests/              # assert_cmd end-to-end, golden/*.json
└── rules-pack/             # crate invoicespan-rules (data)
    ├── profiles.toml
    ├── explanations/peppol-3.0.22.toml
    ├── bt-map/peppol-3.0.22.toml
    └── src/lib.rs          # include_str!, parse, validate
```

Har file 700 lines se kam (Console Project Rules); `main.rs` sirf wiring.

## Crates Ka Rishta

`cli` → `core` → (`rules-pack`, `einvoice-validator`). `rules-pack` sirf `serde` aur `toml` par. `core` mein `std::process::exit`, `println!` ya clap nahin; output string lautata hai aur `cli` likhta hai.

## Engine Slot

P0 mein sirf ek engine; trait sirf itna ke engine ka code ek file mein band rahe (P0G-18).

```rust
pub trait ValidationEngine: Send + Sync {
    fn info(&self) -> EngineInfo;                 // naam, version
    fn rules(&self) -> &RulesInfo;                // 02-data-model "Rules Ki Pehchan"
    fn validate(&self, xml: &[u8]) -> Result<EngineOutput, EngineError>;
}

pub struct EngineOutput { pub findings: Vec<RawFinding>, pub completeness: Completeness }
pub enum Completeness { Complete, Incomplete { not_run: Vec<NotRun> } }
pub struct NotRun { pub name: String, pub reason: NotRunReason }   // Failed | NotRun
pub struct RawFinding {
    pub source: Source,                 // Schematron | Schema
    pub rule_id: Option<String>,        // engine na de to None, kabhi ghari nahin
    pub severity: Severity,             // Fatal | Warning
    pub stylesheet: String,             // "schema" XSD ke liye
    pub location: Option<String>,
    pub line: Option<u32>, pub column: Option<u32>,
    pub message: EngineMessage,         // Schematron: engine ka matn; Schema: sirf kind aur element
}
pub enum EngineError {
    NotXml, TooDeep,                    // exit 2 (D6 mapping)
    Engine { kind: &'static str },      // exit 3; matn nahin, sirf variant ka naam
}
```

- Document type (D5) core khud root aur namespace se dekhta hai; engine ka `Syntax::detect` Invoice aur CreditNote dono ko `Ubl` kehta hai, is liye us par bharosa nahin.
- `EngineError` aur `EngineMessage` mein engine ke error ka matn nahin jata (masking [03](03-security-architecture.md#masking)).

### einvoice-validator Adapter

**Load** (R6, [04](04-api-contracts.md#nateeja-ka-silsila-exit-code-kaise-tay-hota-hai)):

1. Cache: `ISPAN_RULES_DIR` ho to `RuleSetCache::at(dir)`, warna `RuleSetCache::new()` (Result; fail → `RULES_MISSING`).
2. `fetched_rule_set("peppol-bis-billing-ubl", Some(Syntax::Ubl))` → `Result<Option<_>>`; `None` ya error → `RULES_MISSING`.
3. `rule_set.version()` ≠ profile version, ya `einvoice_validator::VERSION` ≠ `engine_version` → `RULES_MISMATCH`.
4. `cache.status(rule_set)`: `Missing` → `RULES_MISSING`, `Invalid` → `RULES_CORRUPT`, cached → aage.
5. `cache.load_rule_set(rule_set)` → `Validator`; fail → `RULES_CORRUPT`. Load ke baad manifest se **mutawaqqa** cheezein yaad rakho: schema hai ya nahin, `unchecked_schema`, aur stylesheets ke naam (Peppol 3.0.22: CEN aur Peppol, do).
6. `RulesInfo`: `version()` aur `sources()` se ([02](02-data-model.md#rules-ki-pehchan-p0g-03)).

`Validator` ek dafa load, har document par reuse.

**Validate:** `validator.validate_with(xml, &ValidateOptions::new().fail_closed(true))` (max_depth default 256, hamare D4 jaisa). `fail_closed(true)` anjaane flag ko Fatal banata hai; yeh takmeel ka saboot nahin, us ke liye neeche.

**Takmeel (D7, P0G-06/08):** `Complete` sirf tab jab yeh sab sach hon:

- Har mutawaqqa stylesheet `report.stylesheets` mein naam se maujood aur us ki `failure` `None` (`report.is_complete()` akela kaafi nahin, zero stylesheets par bhi true ho sakta hai).
- Rule set mein schema hai to woh chala (UBL 2.1), aur `unchecked_schema` jaisi koi "schema nahin chala" ki haalat nahin.
- `no_scenario` `None` (Peppol mein scenario nahin; aaye to anjaana rawayya → `Incomplete`).

Warna `Incomplete`, `not_run` mein failed (`FAILED`) aur na chalne wali (`NOT_RUN`) alag. Schema errors fatal findings hain: mukammal run + schema error = `FAIL`; schema error + kisi stylesheet ki failure = `INCOMPLETE` (3).

**Findings:** `Finding.id` optional hai → `rule_id: None`; location optional. Severity `Fatal`/`Warning`; `Other` (fail_closed ke baad aana nahin chahiye) → Fatal. Schema error se sirf kind, element, line, column.

**Cross-check (test):** run `Complete` ho to hamara PASS/FAIL aur `report.verdict()` (Valid/Invalid) milte hain; na milein to test fail. Incomplete par cross-check nahin.

### Engine Errors

D6 ki mapping (variant par; `Error` `#[non_exhaustive]`, naya variant hamesha 3):

| `einvoice_validator::Error` | Hamara | Exit |
| --- | --- | --- |
| `NotXml` | `NOT_XML` (`INPUT_ERROR`) | 2 |
| `Limit` + `LimitExceeded::Depth` | `TOO_DEEP` (`INPUT_ERROR`) | 2 |
| `Limit` + `Nesting` / `Stack` / `TailCalls` | `ENGINE_FAILED` (`INCOMPLETE`) | 3 |
| `Unsupported` (DOCTYPE, encoding waghera; D2/D3 ke baad aana nahin chahiye) | `ENGINE_FAILED` | 3 |
| `Io`, `Bundle`, `Checksum`, `NotCached`, `Fetch` (validate ke waqt) | `ENGINE_FAILED` | 3 |
| `OptionOutOfRange`, `Transform`, `Internal`, koi naya variant | `ENGINE_FAILED` | 3 |

Load aur fetch ke waqt ke errors R6 aur `rules fetch` ki table mein ([04](04-api-contracts.md)).

## Rules Cache Aur Fetch

- `ispan rules fetch peppol` → engine ka fetch (feature `fetch`): pinned sources aur SHA-256, Rust mein Schematron compile, atomic install. Java nahin.
- Rawayya, `--from-dir` aur concurrency: [04-api-contracts](04-api-contracts.md#rules-fetch).
- `check` kabhi network nahin chhoota (R6 sirf cache parhta hai).

## Pipeline

Run: R2–R7, phir har document D1–D8, phir masking (har output string, [03](03-security-architecture.md#masking)), wazahat aur BT ([02](02-data-model.md)), render. Tafseel aur codes: [04-api-contracts](04-api-contracts.md#nateeja-ka-silsila-exit-code-kaise-tay-hota-hai).

## Testing Ke Do Darje (P0G-01)

1. **Rule ki satah (official unit tests):** Peppol 3.0.22 ke `rules/unit-UBL-*` (pinned commit `38d693d`, CI download karta hai, repo mein nahin). Har case ek ya zyada rules ki tawaqqo deta hai (`success`: rule na lage; `warning`/`error`: rule us darje par lage). `core/tests/conformance.rs` engine adapter se har **Invoice** case chala kar sirf in tawaqqo'at ko milata hai, poori file ka verdict nahin. CreditNote (93) aur Order (4) "chhore, wajah: P0 mein sirf Invoice" gine jate hain. Report: kul, chale, chhore (wajah ke saath), tawaqqo poori, ghalat pass (tawaqqo error/warning, rule na laga), ghalat reject (tawaqqo success, rule laga). Shart: ghalat pass 0, ghalat reject 0. Ginti Claude ke purane test se nahin, isi run se (581/93/4 Codex ki ginti, `Pakka`).
2. **Poori file ki satah (CLI):** hamari farzi files par `ispan check`: PASS, FAIL (fatal), warning-only PASS, XSD-only FAIL, INCOMPLETE, CreditNote/CII par 4, har exit code. Kam az kam ek test dikhaye ke official R001 case par rule ki tawaqqo poori ho magar poori file `FAIL` ho (doosre rules ki wajah se), taa-ke dono darje mix na hon.

Claude ke mutation test ke 12 Saxon crashes kisi ginti mein "match" nahin gine jate.

## CI (unit ke hisaab se, P0G-11)

| Job | Kab se | Kya |
| --- | --- | --- |
| `checks` | P0-01 | `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`, gitleaks |
| `fetch-smoke` | P0-01 | Sirf `fetch` feature ke saath chhota test binary: Peppol 3.0.22 fetch, phir network ke baghair load. Fail ho to P0-01 ruk kar owner (D-02) |
| `conformance` | P0-02 | `ispan rules fetch peppol`, official tests pinned commit se, darja 1 |
| `privacy` | P0-03 | Farzi pehchani values; stdout, stderr, JSON, panic, file naam aur disk mein na milen |
| `coverage` | P0-04a ke baad | Har wazahat ID asal rule set mein; ginti |

Actions full SHA par pinned, `permissions: contents: read`, secrets nahin. `production` mein `.github/workflows/` jaye ya nahin, owner Release phase mein tay karein.
