Document Status: Ready for owner lock (Claude, 2026-12-17). Build `Approved` (owner, 2026-12-17, [ADR-008](../decisions/ADR-008-phase-1-2-build-demand-gate-ke-baghair.md)); scope ke khule sawal S-1 se S-3 [PRD section 6](../prd/01-prd.md#6-sawal-phase-1-ke-lock-se-pehle-owner) mein. [Master roadmap](master-roadmap.md) ke taabe.

# Phase 1 — CLI V1 (lean)

**Maqsad:** German aur Peppol developer ke liye "bana kar rakha" CLI: Peppol 3.0.22 Invoice aur Credit Note, XRechnung 3.0.2 UBL, Peppol 3.1.0 aur `--compare` 3.0.22 se 3.1.0 (S-2 ke baad), har supported profile ke har fatal rule ki saaf wazahat, aur CI mein bani binaries ([PRD](../prd/01-prd.md#v1-support-table-lean), [architecture](../architecture/01-system-architecture.md#v1-phase-1-ki-tabdeeliyan)).
**Bahar:** CII aur ZUGFeRD, EN16931 akela, support report, `rules update`/`use`, crates.io, GitHub Release publish, SARIF, German UI, web checker, API, Java user ke liye.
**Branch:** `development`. Har unit ka apna commit aur us waqt ka agla khaali tag (`0.0.31` se, agar merge `0.0.30` le).
**Code ki shart:** owner S-1 aur S-3 ka jawab de aur PRD aur architecture par "Product Baseline v1 — Locked" aur "Architecture Baseline v1 — Locked" lag jayein. S-2 sirf P1-05 rokta hai. Phir Codex [brief](../briefs/codex-p1-p2-2026-12-17.md) chalaye.
**Har unit ki report:** us unit ke laagu tests ki ginti (kul, chale, pass, chhore wajah ke saath). Chhora test kabhi pass nahin gina jata (P0R-06).
**Nayi dependency:** koi nayi Rust crate nahin. Engine ka version ya fork (S-2) aur Java reference (sirf CI) [version matrix](../architecture/00-version-lock-matrix.md#matrix-v1-phase-1-aur-2) mein; in ke siwa koi bhi nayi dependency D-03 ke tehat owner ki haan.

## Units (Codex)

| Unit | Kya | Acceptance | Depend |
| --- | --- | --- | --- |
| P1-00 | Gap Finder sirf V1 docs par (PRD 01/03/04/05, architecture 00–05 ke V1 hisse, yeh roadmap, brief, ADR-008) | Report `Docs/reports/codex-p1-gap-<date>.md`; findings `P1G-nn` Blocker/Important/Minor; Blocker ho to ruk kar owner aur Claude (P1-C4); sirf Important/Minor ho to report likh kar aage | Owner lock |
| P1-01 | `profiles.toml` schema 2 (`documents`, `stylesheets`, `mandatory_from`, `default` hata), default version tareekh se (BR-16), `--profile id@version`, `rules list` v1, `rules fetch` har profile-version, JSON schema v1 (naye fields, P0 fields wahi), CI `fetch-smoke` har profile-version | Test 1, 2, 9; P0 ke sab tests v1 golden files ke saath hare; `rules list` JSON golden | P1-00 |
| P1-02 | Peppol 3.0.22 Credit Note: D5 `documents` se, engine ke `CreditNote` bundle ka istemal, conformance mein Credit Note cases, farzi samples `examples/invoices/peppol/` (Credit Note PASS aur FAIL) | Test 3; engine paimane report `Docs/reports/codex-p1-engine-peppol-3.0.22-<date>.md` (Credit Note ka hissa): ghalat PASS 0, ghalat reject 0, ghalat darja 0; sirf Order wale cases chhore, wajah ke saath | P1-01 |
| P1-03 | XRechnung 3.0.2 UBL: profile `xrechnung@3.0.2` (Invoice aur Credit Note), scenario report mein, D6a `NO_SCENARIO` (FAIL, exit 1), CII → D5 `NOT_SUPPORTED`; CI `conformance-xrechnung` (KoSIT testsuite, KoSIT validator Java reference, pinned URL aur SHA-256, files repo mein nahin); samples `examples/invoices/xrechnung/` | Test 4; paimane report `codex-p1-engine-xrechnung-3.0.2-<date>.md`: ghalat PASS 0; reference se har UBL case ka verdict aur fatal IDs mile; scenario ki wajah se darje ka farq report mein | P1-01 |
| P1-04 | Wazahat loader v2: har profile-version ki files, `stylesheet` profile ki list se, coverage har profile-version par, ginti `<id>@<version>: explained X of Y` print aur CI artifact | Test 5; Claude ki P1-C1 aur P1-C3 files par golden JSON aur text; coverage job ka nakami test (ID jo `fatal` nahin, ghalat stylesheet) | P1-02, P1-03 |
| P1-05 | Peppol 3.1.0 (S-2 par): engine raasta owner ke faisle ke mutabiq (a: naya engine version; b: fork aur `[patch.crates-io]`), profile `peppol@3.1.0` supported, `mandatory_from = 2027-02-22`, conformance 3.1.0 matrix | Test 6; paimane report `codex-p1-engine-peppol-3.1.0-<date>.md`: ghalat PASS 0, ghalat reject 0. **S-2 ka gate band ho to unit chhoro**, report mein "skipped: S-2" likho, `peppol@3.1.0` maloom-unsupported (exit 4) rahe | P1-04, S-2 |
| P1-06 | `--compare` aur `--fail-on-next` ([04](../architecture/04-api-contracts.md#v1-phase-1-ki-tabdeeliyan)): dono rule sets, document ke bytes ek dafa, compare ki lists (`new_fatal`, `resolved_fatal`, `warning_to_fatal`, `fatal_to_warning`), BR-14 exit, text render ([05](../architecture/05-ui-design-system.md#v1-compare-report-pg-03)), privacy compare ke saath. 3.1.0 unsupported ho to bhi chalta hai (`UNSUPPORTED`) | Test 7; golden JSON aur text: dono supported (agar P1-05 hua), compare unsupported, `--fail-on-next` dono haalaton mein | P1-04 (P1-05 ho to us ke baad) |
| P1-07 | CI `binaries` workflow: sirf tag par 5 targets, har runner par smoke, `SHA256SUMS`, sirf workflow artifacts | Test 10; ek tag par workflow hara, artifacts mein 5 binaries aur checksums; koi GitHub Release, crates.io ya public post nahin | P1-06 |
| P1-08 | README (V1 ka istemal, profiles, compare, binary artifact se install ka tareeqa "Phase 3 tak sirf CI artifact"), `examples/github-actions.yml` V1, samples har profile aur document type, CI `samples` job; layer `AGENTS.md` ki commands | Test 11; README ki har command chal kar dekhi; har sample ka nateeja test se | P1-07 |
| P1-09 | Poore Phase 1 ka aakhri audit aur gap-finder: har test dobara, Break-It, docs aur code ka takraao, Done (Phase 1) ki har shart, coverage X = Y har supported profile par | Report `Docs/reports/codex-p1-audit-<date>.md`; findings `P1X-nn`; Blocker 0 ho to Phase 1 mukammal | P1-08, P1-C1–C3 |

## Units (Claude)

| Unit | Kya | Acceptance | Depend |
| --- | --- | --- | --- |
| P1-C0 | V1 ke docs: ADR-008, PRD aur architecture ke V1 hisse, yeh roadmap, Phase 2 roadmap, Codex brief | Ho chuka (2026-12-17), "Ready for owner lock" | — |
| P1-C1 | Peppol 3.0.22: baqi tamam fatal rules ki wazahat aur BT map (~398 IDs, 22 ho chuke) | `explanations/peppol-3.0.22.toml` aur `bt-map/peppol-3.0.22.toml` mein har fatal ID (Andaza: 420); har ID pinned archive ki usi stylesheet mein `fatal`, BT binding ya message se; report `Docs/reports/claude-p1-c1-<date>.md` | P1-01 ka format (P0 contract wahi) |
| P1-C2 | Peppol 3.1.0: 3.0.22 se farq ki report (naye, hate, message badle, warning se fatal) aur `explanations/peppol-3.1.0.toml`, `bt-map/peppol-3.1.0.toml` (Andaza: 548 IDs) | Har ID tag `3.1.0` (commit `35f81df`) ki Schematron mein `fatal`; farq ki report Codex ke compare golden files ke liye; P1-05 chhoot jaye to bhi files bani rahein (coverage job is profile-version ko tab chalata hai jab woh supported ho) | P1-C1 |
| P1-C3 | XRechnung 3.0.2: XRechnung ke apne fatal rules (Andaza: 46, `BR-DE-*`, `BR-DEX-*`, `BR-TMP-*`) aur CEN rules `EN16931-UBL` ke naam se; `explanations/xrechnung-3.0.2.toml`, `bt-map/xrechnung-3.0.2.toml` | Har ID KoSIT configuration aur XRechnung Schematron 2.6.0 mein `fatal`; scenario se darja badalne wale rules ki list report mein | P1-01 |
| P1-C4 | Sharti: P1-00 ke Blocker ya P1-09 ke findings ka hal docs aur wazahat files mein | Sirf jab findings hon; har finding ka hal report mein | P1-00 / P1-09 |

**Ginti:** Codex 10 units (P1-00 se P1-09; P1-05 S-2 par). Claude 4 (P1-C0 ho chuka, P1-C1 se C3 kaam ke) aur ek sharti (P1-C4). Wazahat ka kaam Claude ka hai kyunke Codex Claude ki files edit nahin karta; code, tests, CI aur README Codex ke.

## Tests

1. **Profiles (P1-01):** `peppol`, `peppol@3.0.22`, `xrechnung`, `xrechnung@3.0.2`, `peppol@3.1.0` (S-2 se pehle exit 4), `en16931` (4), `xyz`, `peppol@9.9` (2). Default version: fixed "aaj" ki tareekh test seam se; `mandatory_from` se pehle aur baad; default unsupported ho to purana supported aur `profile.notice` (BR-16).
2. **JSON v1 (P1-01):** [02 V1](../architecture/02-data-model.md#v1-phase-1-ki-tabdeeliyan) ka har naya field golden files mein; P0 ki har haalat v1 shakal mein; `schema_version = 1`.
3. **Credit Note (P1-02):** engine Peppol corpus ke Credit Note cases conformance mein; poori file: Credit Note PASS, FAIL, warning-only PASS; Invoice-only stylesheet rules Credit Note par na lagein.
4. **XRechnung (P1-03):** har scenario (UBL Invoice, UBL Credit Note, aur jo engine dikhaye); `NO_SCENARIO` dono shaklein (koi nahin, kai) → FAIL 1, `checks` mein `NOT_RUN`; CII → `NOT_SUPPORTED` 4; scenario se badla darja reference se mile; `--profile peppol` par XRechnung invoice aur ulta (sirf jo engine kahe, apni taraf se nahin).
5. **Wazahat v2 (P1-04):** har profile-version ki files load; ghalat `stylesheet` naam par loader ki ghalti; coverage ginti aur nakami tests; finding jis ki wazahat nahin → `explanation: null`, run nahin rukta.
6. **Peppol 3.1.0 (P1-05):** conformance 3.1.0 (agar S-2 ka gate khula); `format-integer()` wale rules ke cases zaroor chalein; 3.0.22 ke nateeje badle nahin.
7. **Compare (P1-06):** 3.0.22 PASS aur 3.1.0 FAIL (naya fatal); 3.0.22 FAIL aur 3.1.0 PASS (resolved); warning se fatal (maslan `PEPPOL-COMMON-R054`); compare unsupported; ghalat compare args (R2); `--fail-on-next` bina `--compare` (R1); dono rule sets mein se ek kharab (R6, 5); exit BR-14 ki har row; privacy: compare par bhi values aur naam masked.
8. **Privacy (P0 ka Test 6, sab units):** har naye profile aur compare par network zero (`check`), disk par koi invoice byte nahin.
9. **Fetch (P1-01, P1-03):** har profile-version ka `rules fetch` aur `--from-dir`; network band par load; XRechnung zip ka hash na mile → 5.
10. **Binaries (P1-07):** har target par `ispan --version`, `ispan rules fetch peppol`, ek PASS aur ek FAIL sample; checksum file binaries se mile.
11. **Samples aur README (P1-08):** `examples/invoices/` ka har sample apna likha nateeja de; CI misaal farzi samples par chale.

## Break-It

| Case | Nateeja |
| --- | --- |
| `--profile peppol@3.0.22 --compare peppol@3.0.22` | `BAD_ARGUMENT` 2 |
| `--profile peppol --compare xrechnung@3.0.2` | `BAD_ARGUMENT` 2 |
| `--fail-on-next` akela | R1, 2 |
| Compare ka version unsupported aur `--fail-on-next` | Asal ka nateeja dikhe, exit kam az kam 4 |
| Compare ke rule set ka cache kharab | 5, message mein `id@version` |
| XRechnung invoice Peppol CustomizationID ke saath, `--profile xrechnung` | `NO_SCENARIO` FAIL 1 |
| XRechnung CII file | `NOT_SUPPORTED` 4 |
| Credit Note `--profile peppol@3.1.0` (S-2 se pehle) | 4 |
| "Aaj" ki tareekh `mandatory_from` ke din | Naya version default |
| Profile file mein do `default`-jaisi entries ya ek id@version do dafa | Load ki ghalti, build/test fail |
| Wazahat file mein ID jo us version mein `fatal` nahin | `coverage` fail |
| 20 MiB + 1 byte Credit Note, DOCTYPE wali XRechnung | P0 jaisa: 2 |
| Compare par invoice ke values `--format json` mein | Masked |
| Binary bina rules ke pehla `check` | `RULES_MISSING` 5 aur `rules fetch` ka ishara |

**Fixtures:** sirf farzi data (`Example GmbH`, `XX00TEST…`). OpenPeppol, CEN aur KoSIT ki files repo mein nahin; CI unhein pinned URL aur SHA-256 se laata hai.

## Done (Phase 1)

Codex ke sab units ke acceptance (P1-05 S-2 ke mutabiq chala ya "skipped: S-2" likha); Claude ke P1-C1 se C3; CI ke sab jobs hare (`checks`, `fetch-smoke`, `conformance`, `conformance-xrechnung`, `privacy`, `coverage`, `samples`, aur tag par `binaries`); har supported profile par coverage X = Y; Console Definition of Done; Codex report `Docs/reports/codex-p1-p2-build-<date>.md` (Roman Urdu); handoff ki aakhri line agla agent. Koi release, publish ya public post nahin (Phase 3).
