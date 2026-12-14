Document Status: Draft (2026-12-14). Phases ki tarteeb Stage 8 par owner manzoor karenge; abhi sirf P0 `Approved`.

# Master Roadmap

## Current Position

- **Marhala:** Product design `Approved` (2026-12-14). Owner ki ijazat se Phase 0 (demand prototype P0) Stage 4–8 ke lock se pehle ([ADR-004](../decisions/ADR-004-p0-prototype.md)).
- **Active phase:** Phase 0, [phase-00-roadmap](phase-00-roadmap.md).
- **Active brief:** [codex-p0-build-2026-12-14](../briefs/codex-p0-build-2026-12-14.md).
- **Rok:** D-01–D-08 `Agreed` (owner, 2026-12-14). P0-00 gap-finder (`0.0.8`), Claude ka hal (`0.0.9`), Codex ki dobara jaanch (`0.0.10`, 7 naye findings) Claude ka hal (`0.0.11`), Codex ki P0-00d (`0.0.12`, 4 findings) aur Claude ka hal (`0.0.13`) ho chuke; Codex ki P0-00f (`0.0.14`) mein 0 findings. Owner ne saaton sawal aur "P0 Build Approved" manzoor kiye (2026-12-14, [ADR-005](../decisions/ADR-005-p0-owner-faisle.md)); ab Codex P0-01 se code. Bahari pilot (hafta 3) OpenPeppol license ki wazahat ke baad.
- **Demand test:** hafta 1–2 P0 ke build ke saath shuru (`Approved`, ADR-005 F-05; [PRD](../prd/01-prd.md#demand-test-ka-calendar-p0g-12)); 5 German teams se rabta aur tareekhein owner.
- **P0 ke baad:** demand test ki shart poori ho to Stage 4–8 (PRD final, lock, architecture lock, roadmap) aur Phase 1.

## Phases

| Phase | Kya | Version | Start gate | Label |
| --- | --- | --- | --- | --- |
| 0 Demand Prototype (P0) | `ispan check` sirf Peppol 3.0.22 UBL Invoice, text/JSON, exit codes, masking, ~20 wazahatein, CI misaal | `0.0.x` | P0 ijazat aur D-01–D-08 (ho chuke); code ke liye P0-00 ke baad owner ki haan | `Approved` (P0) |
| 1 CLI V1 | Support table ke sab profiles (paimane poore hon to), compare, support report, rules update/use, wazahat coverage, install (GitHub Releases, crates.io) | `0.1.0` se | Demand test ki shart, "Product Baseline v1 — Locked", "Architecture Baseline v1 — Locked" | `Candidate` |
| 2 Web Checker | Astro, Cloudflare Pages, browser mein check (data save nahin) | `0.2.0` se | Phase 1 review; web ka license | `Candidate` |
| 3 Hosted API | Owner ka server, Axum, invoices save nahin | `0.3.0` se | Phase 2 review; server ka license | `Candidate` |
| 4 Release | Staging, production, privacy test, license review, release | `1.0.0` tak | Gap Finder `release`, Production Checklist | `Candidate` |
