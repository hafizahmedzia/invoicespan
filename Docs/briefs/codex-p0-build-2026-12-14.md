Document Status: In Use (2026-12-14; P0-00f ke baad build ke liye update, `0.0.15`). 2026-12-15: P0-03a, P0-04, P0-05 aur P0-06 ab [codex-p0-final-2026-12-15](codex-p0-final-2026-12-15.md) se chalte hain; yahan ke Pakke Faisle aur quality gates wahan bhi laagu.

# Brief: InvoiceSpan Phase 0 (P0) Build

- **Kis Ke Liye:** Codex
- **Date:** 2026-12-14
- **Likha:** Claude
- **Branch:** `development` (seedha). Claude ke docs `claude/project-thread-mwgmve` se aate hain; Codex unhein `development` mein merge aur tag karta hai.
- **Manzooriyan:** product design aur P0 (owner, 2026-12-14); [ADR-004](../decisions/ADR-004-p0-prototype.md) D-01–D-08 "P0 Architecture Agreed" (owner, 2026-12-14); [ADR-005](../decisions/ADR-005-p0-owner-faisle.md) saat owner faisle F-01–F-07 aur "P0 Build Approved" (owner, 2026-12-14).
- **Ab code (owner, 2026-12-14):** P0-00 se P0-00f tak sab jaanchein ho chuki, P0-00f (`0.0.14`) mein 0 findings, aur owner ne "P0 Build Approved" kaha. P0-01 se shuru karo (neeche "Kaam"). Owner ke saaton sawal tay hain ([ADR-005](../decisions/ADR-005-p0-owner-faisle.md)); un ka jawab docs mein `Approved` hai, dobara mat poochho.

## P0-00f: P0S Ki Dobara Jaanch

Ho chuki (`0.0.14`, 0 findings); neeche ka matn record ke liye.

- **Parho:** apni report `Docs/reports/codex-p0r-recheck-2026-12-14.md`, Claude ka jawab `Docs/reports/claude-p0s-fixes-2026-12-14.md`, aur `git diff 0.0.12 0.0.13`.
- **Jaancho:** har P0S-01–04 ka hal kaafi hai ya nahin (band / adhoora / ghalat) aur koi naya takraao to nahin bana. Khaas kar `02` Fields ki D6/D7 table aur `checks` ka `sha256`, `04` D6/D7 rows aur `rules fetch`, `05` INCOMPLETE ki line, roadmap Tests 2, 4, 5, 7 aur P0-02/P0-03 ki acceptance.
- **Owner ke sawal** (1–7) ka jawab nahin dena.
- **Report:** `Docs/reports/codex-p0s-recheck-<YYYY-MM-DD>.md` (har P0S ki ek line + naye findings `P0T-01`…, owner ke liye Roman Urdu khulasa). Sirf report, `status.md`, `handoff.md`. Commit `docs: P0S hal ki dobara jaanch (v0.0.X)`, agla khaali tag.

## P0-00d: P0R Ki Dobara Jaanch

Ho chuki (`0.0.12`); neeche ka matn record ke liye.

- **Parho:** apni report `Docs/reports/codex-p0-gap-recheck-2026-12-14.md`, Claude ka jawab `Docs/reports/claude-p0-recheck-fixes-2026-12-14.md` (har P0R ka hal, file aur ikhtilaf), aur `git diff 0.0.10 0.0.11`.
- **Jaancho:** har P0R-01–07 ka hal kaafi hai ya nahin (band / adhoora / ghalat); hal se koi naya takraao to nahin bana. Khaas kar: `03` "File Ka Naam" aur masking ki normalize shakal; `01` "Testing Ke Do Darje" aur "Takmeel" ke `checks`; `02` "Har Haalat Ka JSON", `checks`, `profile.rules` ki stylesheets aur `rules list`; `04` `rules fetch`; roadmap ki P0-02/P0-03 taqseem aur Tests 1–6. Engine ke naam aur rawayya crate 0.4.0 ke source se (`RuleSet::parse`, `FetchedRuleSet::manifest`, `StylesheetReport.sha256`, `fetch/mod.rs` `obtain`).
- **Owner ke sawal** (1–7, Claude ki reports) ka jawab nahin dena; agar kisi sawal ka jawab code shuru karne ko rokta ho to Blocker likho.
- **Report:** `Docs/reports/codex-p0r-recheck-<YYYY-MM-DD>.md` (har P0R ki ek line + naye findings `P0S-01`…, owner ke liye Roman Urdu khulasa). Sirf report, `status.md`, `handoff.md`; docs khud mat badlo. Commit `docs: P0R hal ki dobara jaanch (v0.0.X)`, agla khaali tag.

## Parhai (is tarteeb se)

1. Root `AGENTS.md`, `Docs/repo-map/handoff.md`.
2. [phase-00-roadmap](../roadmap/phase-00-roadmap.md): units, tests, Break-It list. **Yeh tumhari asal checklist hai.**
3. [ADR-004](../decisions/ADR-004-p0-prototype.md), [ADR-003](../decisions/ADR-003-v1-hadein.md).
4. Architecture: [01](../architecture/01-system-architecture.md), [02](../architecture/02-data-model.md), [03](../architecture/03-security-architecture.md), [04](../architecture/04-api-contracts.md), [05](../architecture/05-ui-design-system.md), [00](../architecture/00-version-lock-matrix.md).
5. PRD: [03-business-rules](../prd/03-business-rules-state-machines.md), [04-user-flows](../prd/04-user-flows.md).
6. Layer rules: `core/AGENTS.md`, `cli/AGENTS.md`, `rules-pack/AGENTS.md`.
7. `einvoice-validator` 0.4.0 ki docs (docs.rs) aur source: `Validator`, `ValidateOptions::fail_closed`, `Report` (`stylesheets`, `is_complete`, `schema_errors`), `Error` variants, `RuleSetCache`, `fetched_rule_set`, fetch feature.

## Kaam

Owner ne "P0 Build Approved" kaha (2026-12-14). Units P0-01 se P0-05, [roadmap](../roadmap/phase-00-roadmap.md) ki tarteeb aur tests ke saath (P0-04a Claude). Har unit ke baad:

1. Quality gates: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`.
2. `gitleaks git . --redact`.
3. Commit: `<type>: <wazahat> (vX.Y.Z)`, phir annotated tag `X.Y.Z` (bina `v`), phir `git push --follow-tags origin development`.

| Unit | Commit type | Tag |
| --- | --- | --- |
| P0-00 gap-finder report | `docs` | `0.0.8` (ho chuka) |
| P0-00b dobara jaanch | `docs` | `0.0.10` (ho chuka) |
| P0-00d P0R ki dobara jaanch | `docs` | `0.0.12` (ho chuka) |
| P0-00f P0S ki dobara jaanch | `docs` | agla khaali |
| P0-01 workspace aur CI | `chore` | agla khaali |
| P0-02 engine, check, rules, exit codes, masking (hamesha on) | `feat` | agla khaali |
| P0-03 `--show-values` aur R4, panic, privacy job | `feat` | agla khaali |
| P0-04 wazahat loader | `feat` | agla khaali |
| P0-05 CI misaal, README, audit | `docs` ya `chore` | agla khaali |

P0-00 ke baad Claude ke fixes bhi tag lenge, is liye har unit ka tag us waqt ka agla khaali number; purana tag kabhi move nahin.

## Pakke Faisle (badalne se pehle Claude/owner)

- Exit codes 0–5 aur batch 5 > 4 > 3 > 2 > 1 > 0; jo jaanch mukammal na ho woh kabhi PASS nahin.
- `ValidateOptions::fail_closed(true)`; takmeel ka check [01](../architecture/01-system-architecture.md#einvoice-validator-adapter) ke mutabiq (sirf `is_complete()` kaafi nahin).
- Nateeja ka silsila, JSON aur masking: `04`, `02`, `03` architecture; masking P0-02 se hi.
- Java nahin, invoice ka network par jaana nahin, disk par copy nahin, logs/panic mein invoice data nahin.
- `einvoice-validator = "=0.4.0"`, `default-features = false, features = ["fetch"]`. Agar `fetch` bina `cen-ubl` ke Peppol load na kare to ruko aur report mein likho (owner ka faisla, EUPL), khud feature mat jorna.
- Dependencies sirf D-03 ki list; aur koi chahiye to report mein wajah ke saath, pehle owner.
- OpenPeppol ki files repo mein commit nahin; conformance job download kare. Fixtures sirf farzi data.

## Claude Se Kya Aayega

P0-04a: `rules-pack/explanations/peppol-3.0.22.toml` aur `bt-map/peppol-3.0.22.toml` (~20 rules). P0-04 ka format pehle bana lo; tab tak ek do misaal wali rows se test karo, phir Claude ki file aane par test dobara. Kaunse 20 rules: demand test hafta 1–2 ke nateeje se; tab tak Claude engine test ke mutation run mein sab se zyada aane wale fatal rules lega.

## Report Aur Handoff

- Har unit ki report ek file mein jorte jao: `Docs/reports/codex-p0-build-<YYYY-MM-DD>.md` (Roman Urdu: kya bana, kaunse checks chale aur nateeja, Break-It tests ki list, kya `Pending`, risks). P0-00 ki alag: `Docs/reports/codex-p0-gap-finder-<YYYY-MM-DD>.md`.
- Har unit ke baad `Docs/repo-map/status.md` aur `handoff.md` ki "Aakhri update". Aakhri line agla agent, maslan "P0-04 format tayyar, Claude P0-04a likhe".
- Docs ka matn (PRD, architecture) ghalat lage to khud mat badlo; report mein finding aur Claude theek karega. Sirf woh doc badlo jo layer AGENTS.md usi commit mein kehta hai (maslan naya flag → `04-api-contracts.md`).

## Owner Ko Pehle Batana

Production, release, crates.io publish, koi public post ya nayi dependency: sirf owner ki manzoori se. P0 mein inmein se kuch nahin.
