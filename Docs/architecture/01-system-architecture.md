Document Status: Locked ("Architecture Baseline v1 — Locked", owner, 2026-12-22; [ADR-008](../decisions/ADR-008-cli-v1.md)). Badalna sirf owner ki haan se. P0 ka hissa (2026-12-14; gap-finder P0G-01/03/06/08/11/18 aur dobara jaanch P0R-02/03 aur P0S-01 ke baad). Faisle [ADR-004](../decisions/ADR-004-p0-prototype.md) D-01 se D-08 `Agreed` (owner, 2026-12-14).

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
│   ├── examples/fetch-smoke.rs  # CI fetch-smoke: asal cache par fetch, list aur load
│   └── tests/
│       ├── fixtures/       # sirf farzi invoices
│       └── conformance.rs  # official unit tests (env ISPAN_CONFORMANCE_DIR ho tab)
├── cli/                    # crate invoicespan, bin "ispan"
│   ├── src/main.rs         # sirf wiring: guard::run(app::dispatch)
│   ├── src/app.rs          # clap parser, command dispatch, argument errors
│   ├── src/guard.rs        # catch_unwind, khamosh panic hook, output aur exit code
│   ├── src/commands/{mod.rs,check.rs,rules.rs}
│   └── tests/              # bootstrap.rs, panic.rs (assert_cmd end-to-end); golden/*.json aur *.txt
└── rules-pack/             # crate invoicespan-rules (data)
    ├── profiles.toml
    ├── explanations/peppol-3.0.22.toml
    ├── bt-map/peppol-3.0.22.toml
    └── src/
        ├── lib.rs          # profiles.toml ka catalogue: include_str!, parse
        └── explanations.rs # wazahat aur BT map: include_str!, parse, validate
```

Har file 700 lines se kam (Console Project Rules); `main.rs` sirf wiring.

## Crates Ka Rishta

`cli` → `core` → (`rules-pack`, `einvoice-validator`). `rules-pack` sirf `serde` aur `toml` par. `core` mein `std::process::exit`, `println!` ya clap nahin; output string lautata hai aur `cli` likhta hai.

## Engine Slot

P0 mein sirf ek engine; trait sirf itna ke engine ka code ek file mein band rahe (P0G-18).

Code (`core/src/engine/mod.rs`, `core/src/report.rs`) ki asal shakal. Trait aur engine ki types `pub(crate)` hain, yani crate ke bahar nahin; adapter seedha report ki types (`Info`, `Finding`, `CheckRun`) bharta hai, alag "raw" types nahin.

```rust
pub(crate) trait ValidationEngine: Send + Sync {
    fn info(&self) -> Info;                       // naam, version (report.rs)
    fn rules(&self) -> &RulesInfo;                // 02-data-model "Rules Ki Pehchan"
    fn validate(&self, xml: &[u8]) -> Result<EngineOutput, EngineError>;
}
pub(crate) struct EngineOutput { pub checks: Vec<CheckRun>, pub findings: Vec<Finding> }
pub struct CheckRun {                   // har mutawaqqa jaanch, manifest ki tarteeb (02 "checks")
    pub name: String,                   // "ubl-2.1", "CEN-EN16931-UBL", "PEPPOL-EN16931-UBL"
    pub kind: &'static str,             // "SCHEMA" | "STYLESHEET"
    pub sha256: Option<String>,         // stylesheet: report se; schema: None
    pub status: CheckStatus,            // Ran | Failed | NotRun
}
pub struct Finding {
    pub source: &'static str,           // "SCHEMATRON" | "SCHEMA"
    pub rule_id: Option<String>,        // engine na de to None, kabhi ghari nahin
    pub severity: &'static str,         // "FATAL" | "WARNING"
    pub stylesheet: String,             // CheckRun.name jis ne finding di
    pub location: Option<String>,       // engine ki khaali string → None
    pub line: Option<u32>, pub column: Option<u32>,
    pub bt: Vec<String>,                // adapter khaali chhorta hai; explain bharta hai
    pub message: String,                // Schematron: engine ka matn; Schema: sirf kind aur element
    pub explanation: Option<Explanation>, // adapter None; explain bharta hai
}
pub(crate) enum EngineError {
    NotXml, TooDeep,                    // exit 2 (D6 mapping)
    Failed,                             // exit 3, ENGINE_FAILED; engine ka matn nahin
}
```

- Document type (D5) core khud root aur namespace se dekhta hai; engine ka `Syntax::detect` Invoice aur CreditNote dono ko `Ubl` kehta hai, is liye us par bharosa nahin.
- `EngineError` mein engine ke error ka matn nahin jata, aur Schema finding ke `message` mein sirf kind aur element (masking [03](03-security-architecture.md#masking)).

### einvoice-validator Adapter

**Load** (R6, [04](04-api-contracts.md#nateeja-ka-silsila-exit-code-kaise-tay-hota-hai)):

1. Cache: `ISPAN_RULES_DIR` ho to `RuleSetCache::at(dir)`, warna `RuleSetCache::new()` (Result; fail → `RULES_MISSING`).
2. `fetched_rule_set("peppol-bis-billing-ubl", Some(Syntax::Ubl))` → `Result<Option<_>>`; `None` ya error → `RULES_MISSING`.
3. `rule_set.version()` ≠ profile version, ya `einvoice_validator::VERSION` ≠ `engine_version` → `RULES_MISMATCH`.
4. `cache.status(rule_set)`: `Missing` → `RULES_MISSING`, `Invalid` → `RULES_CORRUPT`, cached → aage.
5. `cache.load_rule_set(rule_set)` → `Validator`; fail → `RULES_CORRUPT`. Load ke baad `RuleSet::parse(rule_set.manifest())` se **mutawaqqa** cheezein yaad rakho: `schema` (Peppol: `ubl-2.1`), `unchecked_schema`, aur har stylesheet ka naam, version aur SHA-256 (Peppol 3.0.22: `CEN-EN16931-UBL` 1.3.16 aur `PEPPOL-EN16931-UBL` 3.0.22). Parse fail ya stylesheet list khaali → `RULES_CORRUPT`.
6. `RulesInfo`: `version()`, `sources()` aur step 5 ki stylesheets se ([02](02-data-model.md#rules-ki-pehchan-p0g-03-p0r-03)).

`Validator` ek dafa load, har document par reuse.

**Validate:** `validator.validate_with(xml, &ValidateOptions::new().fail_closed(true))` (max_depth default 256, hamare D4 jaisa). `fail_closed(true)` anjaane flag ko Fatal banata hai; yeh takmeel ka saboot nahin, us ke liye neeche.

**Takmeel (D7, P0G-06/08, P0R-03):** adapter har document par `checks` banata hai, phir document `Complete` sirf tab jab har entry `Ran` ho:

- **Stylesheet:** load ke waqt manifest ki har stylesheet (Peppol 3.0.22: do) ki ek entry. `report.stylesheets` mein usi naam ki report ho aur `failure` `None` → `Ran` (sha256 report se); `failure` ho → `Failed`; report hi na ho → `NotRun`. `report.is_complete()` akela kaafi nahin (sirf mili hui stylesheets dekhta hai, zero par bhi true).
- **Schema:** engine 0.4.0 mein "schema chala" ka alag flag nahin. Manifest mein `schema` (Peppol: `ubl-2.1`) ho aur `unchecked_schema` `None` ho to engine har validate mein schema chalata hai ya error deta hai (D6); is liye entry `Ran`. `unchecked_schema` `Some` ho → `NotRun`. Saboot P0-02 mein: sirf schema ki ghalti wali farzi invoice ka `SCHEMA` finding.
- **Scenario:** `no_scenario` `Some` → sab stylesheets `NotRun` (Peppol mein scenario nahin; aaye to anjaana rawayya).

Kam az kam ek entry `Ran` na ho to D7, verdict `INCOMPLETE`. Engine report ke bajaye seedhi ghalti de to `checks` bante hi nahin (`[]`) aur D6 ki mapping (neeche) lagti hai, kisi khaas jaanch ko `Failed` nahin kaha jata (P0S-01). Schema errors fatal findings hain: mukammal run + schema error = `FAIL`; schema error + kisi stylesheet ki failure (engine aise mein `Transform` ko report ki `failure` banata hai) = `INCOMPLETE` (3).

**Findings:** `Finding.id` optional hai → `rule_id: None`; engine `location` khaali string de sakta hai → `None`. Severity `Fatal`/`Warning`; `Other` (fail_closed ke baad aana nahin chahiye) → Fatal. Schema error se sirf kind, element, line, column.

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

Run: R2–R7, phir har document D1–D6. Engine ki report milte hi findings ki masking (message aur location, [03](03-security-architecture.md#masking)) aur wazahat aur BT ([02](02-data-model.md)) lagti hain, phir D7 (takmeel: har mutawaqqa check `RAN`) aur D8 (verdict). D8 ka faisla sirf finding ki severity/source aur checks par hai, masking ya wazahat par nahin (`core/src/input.rs`). Aakhir mein render (masked mode mein file ka naam sirf `#n`). Tafseel aur codes: [04-api-contracts](04-api-contracts.md#nateeja-ka-silsila-exit-code-kaise-tay-hota-hai).

## Testing Ke Do Darje (P0G-01, P0R-02)

1. **Rule ki satah (official unit tests, CI `conformance`):** Peppol 3.0.22 ke `rules/unit-UBL-*` (pinned commit `38d693d`, CI download karta hai, repo mein nahin). Har case ek ya zyada tawaqqo deta hai: `success` (rule na lage), `warning` ya `error` (rule usi darje par lage). `core/tests/conformance.rs` engine adapter se har **Invoice** case chala kar sirf in tawaqqo'at ko milata hai, poori file ka verdict nahin.
   - **Pehle takmeel:** har chalne wala case `Complete` ho (02 `checks` sab `RAN`). Kisi case ka `INCOMPLETE`, engine error ya crash = **job fail**, chahe us ki tawaqqo `success` ho. Wajah: stylesheet na chale to rule bhi nahin lagta, aur `success` jhoota poora lagta.
   - **Phir har tawaqqo:** `success` → ID findings mein nahin. `error` → ID kam az kam ek dafa `FATAL`. `warning` → ID kam az kam ek dafa `WARNING`. ID mile magar doosre darje par (maslan `warning` ki jagah `FATAL`) = **ghalat darja**, tawaqqo poori nahin.
   - **Ginti (report mein):** kul cases; chale; chhore (wajah ke saath); kul tawaqqo'at; poori; ghalat pass (`error`/`warning` tawaqqo, ID na mili); ghalat reject (`success` tawaqqo, ID mili); ghalat darja; adhoore cases.
   - **Job fail jab:** ghalat pass, ghalat reject, ghalat darja ya adhoora case 0 se zyada; koi case be-wajah chhora; chalne wale Invoice cases 0 (khaali test set, maslan download ka raasta badla); koi tawaqqo be-nateeja (na poori, na nakam gini).
   - **Sirf yeh chhore ja sakte hain:** pehle se bataye CreditNote (93) aur Order (4), wajah "P0 mein sirf Invoice". Ginti isi run se, Claude ke purane test se nahin (581/93/4 Codex ki ginti, `Pakka`); 581 se farq ho to report mein wajah.
2. **Poori file ki satah (CLI):** hamari farzi files par `ispan check`: PASS, FAIL (fatal), warning-only PASS, XSD-only FAIL, INCOMPLETE, CreditNote/CII par 4, har exit code. Kam az kam ek test dikhaye ke official R001 case par rule ki tawaqqo poori ho magar poori file `FAIL` ho (doosre rules ki wajah se), taa-ke dono darje mix na hon.
3. **Darja 1 ke apne nakami tests (P0-02):** conformance runner ko do jaan boojh kar bigri haalaton par chala kar dikhana ke job fail hota hai: (a) R001 ke `success` case par `PEPPOL-EN16931-UBL` stylesheet ki report hata kar (adapter ke test seam se, engine badle baghair) → adhoora case, fail; (b) ek `warning` tawaqqo wale case par finding ka darja `FATAL` kar ke → ghalat darja, fail. Test seam sirf `#[cfg(test)]`.

Claude ke mutation test ke 12 Saxon crashes kisi ginti mein "match" nahin gine jate.

## CI (unit ke hisaab se, P0G-11)

| Job | Kab se | Kya |
| --- | --- | --- |
| `checks` | P0-01 | `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`, gitleaks |
| `fetch-smoke` | P0-01 | Sirf `fetch` feature ke saath chhota test binary: Peppol 3.0.22 fetch, phir network ke baghair load. Fail ho to P0-01 ruk kar owner (D-02) |
| `conformance` | P0-02 | `ispan rules fetch peppol`, official tests pinned commit se, darja 1 |
| `privacy` | P0-03 | Farzi pehchani values aur file ke naam; stdout, stderr, JSON, panic aur disk mein na milen ([roadmap](../roadmap/phase-00-roadmap.md) Test 6) |
| `coverage` | P0-04 (P0-04a ki files ke saath) | Official 3.0.22 Schematron download kar ke (repo se bahar): har wazahat ID usi `stylesheet` mein `fatal` ke saath; har BT/BG syntax binding ya rule ke message se; dono files ke keys ek; ginti report mein. [02](02-data-model.md#rules-packexplanationspeppol-3022toml) ka contract |

**Rules ki mehfooz copy (2026-12-23):** `conformance`, `privacy` aur `coverage` rules ka folder GitHub ke cache se lete hain, taa-ke Maven Central har run par na roke (HTTP 429). Key engine (`vendor/`, `core/src/engine/`), Rust aur dependencies se banti hai, is liye engine badle to naya download. `ispan rules update` copy ko har dafa dobara jaanchta hai. `fetch-smoke` cache kabhi istemal nahin karta: asal download ki jaanch wahi hai.

Actions full SHA par pinned, `permissions: contents: read`, secrets nahin. `production` mein `.github/workflows/` jaye ya nahin, owner Release phase mein tay karein.

## Aage: Phase 2 Wazahat Pages (W0)

`Approved` (owner, 2026-12-17); P0 ka hissa nahin.

- **Dhancha:** `web/` mein Astro static site, Cloudflare Pages par (`invoicespan.ahmedzia.cc`). Koi backend, Tunnel, database ya log nahin.
- **W0:** pages sirf `rules-pack/explanations/` aur `bt-map/` se build hon; invoice ya engine nahin.

## Aage: Phase 4 Browser Checker (W1, Deferred)

`Deferred` ([ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md)): sirf jab demand kamyab ho. Neeche ka naap sirf record hai. Hosted API Phase 5 (`Deferred`).

- **W1 engine:** `invoicespan-core` WASM (`wasm32-unknown-unknown`) mein, Web Worker ke andar. Naap (Claude, 2026-12-17, `opt-level = "z"`, LTO): `einvoice-validator` 0.4.0 (`default-features = false`) aur `einvoice-schematron` 0.4.0 ka cdylib 4.79 MB, gzip ~0.83 MB. Aaj `invoicespan-core` wasm32 par compile nahin hota, kyunke `engine/einvoice.rs` crate ke `RuleSetCache`, `FetchOptions` aur `fetched_rule_set` istemal karta hai jo WASM par band hain; is liye "bundle bytes se load" ka raasta chahiye.
- **W1 rules:** browser OpenPeppol ki Schematron files pinned commit par `raw.githubusercontent.com` se khud laye (CORS `*`, 2026-12-17 ko jaancha), `einvoice-schematron` se compile kare aur engine ke pinned compiled SHA-256 se milaye; IndexedDB mein cache. ISO Schematron skeleton Maven Central se browser mein nahin aa sakta (CORS header nahin, 2026-12-17), is liye woh hamari site se, us ki license (ph-schematron, `Andaza` Apache-2.0) tasdeeq ke baad. Hamari site koi OpenPeppol file serve nahin karti.
- **Privacy:** invoice sirf browser memory mein; CSP `connect-src` sirf `'self'` aur `raw.githubusercontent.com`, taa-ke page ka code bhi invoice bahar na bhej sake; analytics bina cookie aur bina invoice data. CLI ka masking aur F-07 web report par bhi.
- **Barabari:** web aur CLI ek hi farzi samples par ek jaisa JSON (golden test).

## V1 (Phase 1)

`Approved` ([ADR-008](../decisions/ADR-008-cli-v1.md)). Upar ka P0 dhancha qaim; sirf yeh badalta hai. Units: [phase-01](../roadmap/phase-01-roadmap.md). Saboot: [engine test 2](validation-evidence.md).

### Nayi Aur Badli Files

```text
vendor/                              # V1-A: engine ke do crates, patch ke saath; workspace se bahar (exclude)
├── README.md                        # kyun, asal version aur hash, kab hatana hai
├── peppol-3.1.0.patch               # asal package se farq
├── einvoice-xpath-eval/             # + format-integer (sirf "0", "00" jaisi shakal)
└── einvoice-validator/              # + Peppol 3.1.0 ki pins; bundles/ (CEN files) nikaal kar
core/src/
├── engine/einvoice.rs               # rules load karna aur ek document chalana; engine ki akeli import jagah (qaida wahi)
├── engine/einvoice/cache.rs         # usi ka hissa: kaunsa package chahiye, fetch, list
├── engine/policy.rs                 # har profile: scenario ki list, INFO ka qaida; engine import nahin
├── compare.rs                       # do reports ka farq
└── selection.rs                     # `rules use` ki file parhna aur likhna
rules-pack/
├── explanations/{peppol-3.1.0,xrechnung-3.0.2,en16931-1.3.16}.toml
├── explanations/cii/{xrechnung-3.0.2,en16931-1.3.16}.toml   # wahi profiles, CII ke element
├── bt-map/{peppol-3.1.0,xrechnung-3.0.2,en16931-1.3.16}.toml
└── bt-map/cii/{xrechnung-3.0.2,en16931-1.3.16}.toml
scripts/check_vendor.py              # crates.io ka package (hash) + patch = vendor/
.github/workflows/release-build.yml  # binaries banana aur chalana; upload nahin
```

Scenario aur darje ka hisaab `policy.rs` mein rehta hai, engine ke types ke baghair.

Ek profile ke andar har format ka apna rule set hai ([02](02-data-model.md#profilestoml-schema-3)); `Rules` mein har rule set ka apna adapter, aur document ki qism (D5) chunti hai. Sab adapters invoice parhne se pehle load hote hain, taa-ke kharab pack hamesha exit 5 de.

### Adapter Kai Profiles Ke Liye

| Cheez | Peppol 3.0.22, 3.1.0 | XRechnung 3.0.2 | EN16931 1.3.16 |
| --- | --- | --- | --- |
| `fail_closed` | `true` (P0 jaisa) | `false`; warna 298 mein se 52 sahi files radd hoti hain | `true` |
| Package | OpenPeppol | KoSIT | Wahi KoSIT package, sirf CEN ki stylesheet (`part`) |
| Scenario | Nahin; aaye to anjaana rawayya, `INCOMPLETE` | Lazmi, aur sirf yeh 5: Invoice, Extension Invoice, CVD Invoice, Credit Note, CVD Credit Note. CII ke 3: standard, Extension, CVD | Nahin; hamara chhota manifest scenarios rakhta hi nahin |
| Scenario na mila, ya aam EN16931 wala mila | – | `FAIL`, `PROFILE_MISMATCH` (V1-C). Engine ke nateeje chhor diye jate hain | – |
| Mutawaqqa stylesheets (takmeel) | Manifest ki sab | Mile hue scenario ki: `EN16931-UBL`, `XRechnung-UBL`; CII par `EN16931-CII`, `XRechnung-CII` | `EN16931-UBL`; CII par `EN16931-CII` |

**Darja:** hamesha engine ke `severity` se, jis mein KoSIT ka `customLevel` lag chuka hota hai; `flag` se kabhi nahin.

| Engine | Hamara |
| --- | --- |
| `Fatal` | `FATAL` |
| `Warning` | `WARNING` |
| `Other`, jab flag `information` ho ya scenario ne khud yeh darja diya ho | `INFO` |
| `Other`, koi aur flag ya flag nahin | `FATAL` (anjaani cheez PASS nahin karwati) |

Cross-check (test): `Complete` run par hamara PASS/FAIL = engine ka `verdict()`, siwaye `PROFILE_MISMATCH` ke.

### Version Ka Chunao

`load_profile` ko aaj ki UTC tareekh caller deta hai (`SystemTime` se; test apni tareekh deta hai). Tarteeb: `--profile` mein likha version, phir `rules use` ki file, phir tareekh wala default (BR-14). Machine ki ghari ghalat ho to default bhi ghalat ho sakta hai; is liye report mein version hamesha likha hota hai.

### Compare

Dono versions ke rules load hote hain (do `Validator`). Har document dono par chalta hai; masking dono par. Findings ka jor `(source, rule_id, location)` par, ginti samet:

| Farq | Kab |
| --- | --- |
| `NEW` | Sirf next mein |
| `GONE` | Sirf base mein |
| `STRICTER` / `LOOSER` | Dono mein, darja barha / ghata |

Dono mein se koi document adhoora ho to farq ki list nahin banti (`changes: null`), taa-ke adhoora nateeja "koi farq nahin" na lage. Rule ka naam badle (`BR-AF-*` → `BR-IG-*`) to `GONE` aur `NEW` dono dikhte hain.

### Engine Ka Patch

- Root `Cargo.toml`: `[patch.crates-io]` mein do `path` lines. `deny.toml` ki git wali pabandi nahin tootti.
- `check_vendor.py`: crates.io se dono packages (SHA-256 `versions.lock.json` se), `bundles/`, `tests/`, `examples/` hata kar patch lagata hai aur `vendor/` se byte ba byte milata hai. Is se jaanchne wale ko sirf patch parhna parta hai.
- Hatana: upstream mein 3.1.0 aa jaye to `vendor/`, patch lines aur script hatao, conformance chalao.

### CI V1

| Job | Kya |
| --- | --- |
| `checks` | + `check_vendor.py` |
| `conformance` | Teen alag jobs saath saath: Peppol 3.0.22, Peppol 3.1.0, aur XRechnung ke saath EN16931 (KoSIT validator 1.6.3, Java sirf CI mein) |
| `coverage` | Har profile ka har fatal rule, aur woh CEN warnings jinhein XRechnung error banata hai: wazahat maujood, sahi stylesheet |
| `privacy`, `fetch-smoke` | Naye commands aur teeno packs |
| `release-build` | 5 platforms ki binary, SHA-256, `LICENSES` file; har platform par farzi invoice ki jaanch. Sirf `release:` wale commit ke tag par chalta hai (2026-12-23; baqi tags par skip, ADR-011); na GitHub Release, na artifact upload (public repo ka artifact har signed-in GitHub user utaar sakta hai). Upload Phase 3 mein |

Binaries: Linux x64 aur arm64, macOS Intel aur Apple, Windows x64. Binary mein koi OpenPeppol, CEN ya KoSIT rule nahin. UBL 2.1 XSD engine ke andar hai, is liye `LICENSES` mein OASIS, UN/CEFACT aur W3C ke matn bhi. macOS/Windows par code signing nahin (paid certificate); asar aur hal Phase 3 mein.
