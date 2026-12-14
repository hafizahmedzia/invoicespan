Document Status: Locked (ADR; faisla neeche Status line mein; append-only)

# ADR-005: P0 Ke Saat Owner Faisle Aur Build Ki Manzoori

- **Date:** 2026-12-14
- **Status:** Accepted (owner, 2026-12-14). Owner ke alfaaz: "Sub manzoor p0 approved", saat sawalon wali post ke jawab mein jis ne "Saaton manzoor aur P0 Build Approved" likhne ko kaha tha. Is liye saaton faisle `Approved` aur "P0 Build Approved" mil gaya.

## Context

P0 ke docs teen dafa Codex ki jaanch se guzre: [P0-00](../reports/codex-p0-gap-finder-2026-12-14.md) (18 findings), [P0-00b](../reports/codex-p0-gap-recheck-2026-12-14.md) (7), [P0-00d](../reports/codex-p0r-recheck-2026-12-14.md) (4) aur [P0-00f](../reports/codex-p0s-recheck-2026-12-14.md) (0 findings, `0.0.14`). Saat sawal owner ke paas the ([1–6](../reports/claude-p0-gap-fixes-2026-12-14.md#owner-ke-sawal-meri-tajweez-ke-saath), [7](../reports/claude-p0-recheck-fixes-2026-12-14.md#owner-ke-sawal)), aur code ke liye alag haan chahiye thi ([Docs README](../README.md#kaunsi-file-faisla-karti-hai)).

## Decision

- **F-01 `--show-values`:** asal values (aur file ke raaste) sirf jab stdout aur stderr dono terminal hon aur `CI` env set na ho; warna run R4 par `SHOW_VALUES_NOT_ALLOWED`, exit 2 ([03-security](../architecture/03-security-architecture.md#--show-values)).
- **F-02 File ki had:** ek document 20 MiB = **20,971,520 bytes** tak; 20,971,521 se `TOO_LARGE`, file aur stdin dono par ([04](../architecture/04-api-contracts.md#input)). Owner ko dikhayi gayi post mein "20 MB" likha tha; docs ki tajweez shuru se bytes mein yahi thi, is liye yahi darj. Owner exactly 20,000,000 chahein to naya ADR.
- **F-03 Input:** P0 sirf UTF-8 (BOM theek) le; UTF-16 aur doosri encodings `UNSUPPORTED_ENCODING`, DOCTYPE wali XML `DOCTYPE_NOT_ALLOWED`, dono exit 2 (BR-04).
- **F-04 Rules ki pehchan:** rules ka version aur hash sirf `einvoice-validator` ke pins aur catalogue se (BR-12, [02](../architecture/02-data-model.md#rules-ki-pehchan-p0g-03-p0r-03)).
- **F-05 Demand test:** hafta 1–2 P0 ke build ke saath shuru. 5 German teams se rabta aur tareekhein owner ki ([PRD](../prd/01-prd.md#demand-test-ka-calendar-p0g-12)).
- **F-06 OpenPeppol license:** bahari pilot (hafta 3) se pehle OpenPeppol se tahreeri wazahat. Claude ne [email ka draft](../briefs/owner-openpeppol-license-email-2026-12-14.md) banaya; bhejna owner ka. Jawab tak OpenPeppol files repo ya binary mein nahin (ADR-003, D-07 jaisa).
- **F-07 File ka naam:** masked mode mein text, JSON aur stderr mein file ya folder ka raasta nahin; entry `#n` se, JSON mein `path: null` (BR-13, [03-security](../architecture/03-security-architecture.md#file-ka-naam-p0r-01)).
- **Build:** "P0 Build Approved". Codex [phase-00 roadmap](../roadmap/phase-00-roadmap.md) ki tarteeb se P0-01 se code shuru kare.

## Consequences

- In saat jagahon par docs ke `Candidate` labels `Approved` (ADR-005) ho gaye.
- P0-03 ki shart (sawal 1 ka jawab) poori; P0-03 phir bhi P0-02 ke baad.
- Pilot (hafta 3) OpenPeppol ke jawab ka intezar karega; P0-01 se P0-05 ka code nahin.
- PRD aur architecture abhi bhi `Draft`; poora lock Phase 1 se pehle (ADR-004).
