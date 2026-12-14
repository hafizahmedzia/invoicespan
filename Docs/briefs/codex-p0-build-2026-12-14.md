# Brief: InvoiceSpan Phase 0 (P0) Build

- **Kis Ke Liye:** Codex
- **Date:** 2026-12-14
- **Likha:** Claude
- **Branch:** `development` (seedha). Claude ke docs `claude/project-thread-mwgmve` se aate hain; Codex unhein `development` mein merge aur tag karta hai.
- **Manzooriyan:** product design aur P0 (owner, 2026-12-14); [ADR-004](../decisions/ADR-004-p0-prototype.md) D-01–D-08 "P0 Architecture Agreed" (owner, 2026-12-14).
- **Abhi sirf P0-00 (owner, 2026-12-14):** is session mein koi code nahin. P0-00 ki report likho aur ruko. P0-01 se code tab shuru hoga jab report ke Blockers Claude theek kar de aur owner alag se code ki haan de.

## P0-00: Poore Docs Par Gap Finder

Console `skills/gap-finder`: modes `architecture` aur `phase` ek hi report mein, aur PRD ka silsila (mode `prd` ka woh hissa; design canvas ka hissa CLI par laagu nahin). Docs Claude ne likhe, is liye jaanch tum karo.

**Kya parhna hai (sab):** `Docs/prd/00-product-design.md`, ADR-001 se ADR-004 aur `Docs/decisions/README.md`, `Docs/prd/01`–`05`, `Docs/architecture/00`–`05`, `Docs/roadmap/master-roadmap.md` aur `phase-00-roadmap.md`, yeh brief, root `AGENTS.md`, `core/`, `cli/`, `rules-pack/` ke `AGENTS.md`, `Docs/repo-map/` (status, source of truth, handoff), aur `Docs/reports/engine-test-2026-12-14.md`.

**Kya dhoondhna hai:**
1. **Takraao:** do files ek cheez alag batayen (exit codes, verdicts, flags, masking fields, versions, tags, kaun kya karega, labels `Approved`/`Candidate`).
2. **Chhooti cheez:** product design ka koi faisla, safar (J), "agar aisa ho to" ya qaida jo PRD, architecture ya roadmap mein kahin nahin pohancha; ya P0 ke scope ki cheez jis ka unit ya test nahin.
3. **Toote silsile:** J → UF → PG; BR → architecture → test; har exit code aur har Break-It case ka test; har error code (`02-data-model`) ka kahin istemal.
4. **Engine ki haqeeqat:** architecture mein `einvoice-validator` 0.4.0 ke jo naam aur rawayye likhe (`fail_closed`, `Report::is_complete`, `Error` variants, `RuleSetCache`, `fetch` bina `cen-ubl`) woh crate ki asal docs/source se milao. Agar `fetch` bina `cen-ubl` Peppol load nahin karta to Blocker.
5. **Codex ke liye kami:** koi cheez jo code likhte waqt andaza lagwaye (naam, shakal, hadd), ya do tareeqon se samjhi ja sake.
6. **Console qaiday:** Large Project Rules, Engineering Rules (Locked 0.2.11), Document Status, ADR append-only, production mein docs nahin, versioning.
7. **Over-engineering:** P0 ke liye zaroorat se zyada cheez.

**Report:** `Docs/reports/codex-p0-gap-finder-<YYYY-MM-DD>.md`, findings `P0G-01`… har ek: darja (Blocker / Important / Minor), file aur jagah, kya ghalat, saboot, tajweez, aur kaun theek kare (Claude docs, owner faisla). Aakhir mein owner ke liye Roman Urdu khulasa: code shuru karne ke liye tayyar ya nahin.

**Commit:** sirf report, `status.md` aur `handoff.md` (aakhri line: "P0-00 report tayyar, Claude Blockers theek kare"). `docs: P0 docs par gap-finder report (v0.0.8)`, tag `0.0.8`. Docs khud theek mat karo.

## Parhai (is tarteeb se)

1. Root `AGENTS.md`, `Docs/repo-map/handoff.md`.
2. [phase-00-roadmap](../roadmap/phase-00-roadmap.md): units, tests, Break-It list. **Yeh tumhari asal checklist hai.**
3. [ADR-004](../decisions/ADR-004-p0-prototype.md), [ADR-003](../decisions/ADR-003-v1-hadein.md).
4. Architecture: [01](../architecture/01-system-architecture.md), [02](../architecture/02-data-model.md), [03](../architecture/03-security-architecture.md), [04](../architecture/04-api-contracts.md), [05](../architecture/05-ui-design-system.md), [00](../architecture/00-version-lock-matrix.md).
5. PRD: [03-business-rules](../prd/03-business-rules-state-machines.md), [04-user-flows](../prd/04-user-flows.md).
6. Layer rules: `core/AGENTS.md`, `cli/AGENTS.md`, `rules-pack/AGENTS.md`.
7. `einvoice-validator` 0.4.0 ki docs (docs.rs) aur source: `Validator`, `ValidateOptions::fail_closed`, `Report` (`stylesheets`, `is_complete`, `schema_errors`), `Error` variants, `RuleSetCache`, `fetched_rule_set`, fetch feature.

## Kaam

Owner ki code wali haan ke baad units P0-01 se P0-05, roadmap ki tarteeb se. Har unit ke baad:

1. Quality gates: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`.
2. `gitleaks git . --redact`.
3. Commit: `<type>: <wazahat> (vX.Y.Z)`, phir annotated tag `X.Y.Z` (bina `v`), phir `git push --follow-tags origin development`.

| Unit | Commit type | Tag |
| --- | --- | --- |
| P0-00 gap-finder report | `docs` | `0.0.8` |
| P0-01 workspace aur CI | `chore` | agla khaali |
| P0-02 engine, check, rules, exit codes | `feat` | agla khaali |
| P0-03 masking aur privacy | `feat` | agla khaali |
| P0-04 wazahat loader | `feat` | agla khaali |
| P0-05 CI misaal, README, audit | `docs` ya `chore` | agla khaali |

P0-00 ke baad Claude ke fixes bhi tag lenge, is liye har unit ka tag us waqt ka agla khaali number; purana tag kabhi move nahin.

## Pakke Faisle (badalne se pehle Claude/owner)

- Exit codes 0–5 aur batch 5 > 4 > 3 > 2 > 1 > 0; jo jaanch mukammal na ho woh kabhi PASS nahin.
- `ValidateOptions::fail_closed(true)`; `Report::is_complete()` false → `INCOMPLETE`.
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
