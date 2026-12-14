Document Status: Locked (ADR; faisla neeche Status line mein; append-only)

# ADR-004: Demand Prototype P0 Lifecycle Se Pehle, Aur Us Ka Dhancha

- **Date:** 2026-12-14
- **Status:** Accepted for P0 (owner: "Product Design Approved" aur P0 ki ijazat, 2026-12-14). D-01 se D-08 `Agreed` (owner: "P0 Architecture Agreed", 2026-12-14). Code ka aaghaz phir bhi P0-00 gap-finder report ke baad owner ki alag haan se (owner, 2026-12-14).

## Context

Console ka lifecycle code se pehle PRD lock (Stage 6), architecture lock (Stage 7) aur roadmap (Stage 8) maangta hai. InvoiceSpan ka product design 30 din ka demand test pehle rakhta hai, jis ke hafta 3–4 ke liye chalne wala chhota tool chahiye ([product design](../prd/00-product-design.md) section 11). Owner ne 2026-12-14 ko product design aur P0 dono manzoor kiye.

InvoiceSpan sirf CLI hai (V1 mein koi UI screen nahin), is liye Design Rules ke Gates 2–3 (rang, font, canvas) CLI par laagu nahin; web checker ke phase mein honge.

## Decision

- **P0 Lifecycle Se Pehle:** P0 ([phase-00 roadmap](../roadmap/phase-00-roadmap.md)) PRD lock aur architecture lock se pehle banega. PRD (`01`–`05`) aur architecture (`00`–`05`) abhi P0 ki had tak `Draft` hain; Phase 1 se pehle poore lifecycle (gap-finder `prd`, "Product Baseline v1 — Locked", gap-finder `architecture`, "Architecture Baseline v1 — Locked") se guzrenge.
- **Version:** P0 Phase 0 hai, is liye `0.0.x`. Phase 1 `0.1.0` se.
- **D-01 Workspace:** root par Cargo workspace, teen crates: `core/` → `invoicespan-core` (library), `cli/` → `invoicespan` (binary `ispan`), `rules-pack/` → `invoicespan-rules` (profiles ka metadata aur wazahatein, data crate).
- **D-02 Engine Features:** `einvoice-validator` 0.4.0 `default-features = false, features = ["fetch"]`. Peppol rules fetch se aate hain; CEN aur PDF ke built-in artifacts binary mein nahin (EUPL ka bojh kam).
- **D-03 Dependencies:** `einvoice-validator`, `clap` (arguments), `serde` aur `serde_json` (JSON report), `toml` (rules-pack ki files), `roxmltree` (masking ke liye values memory mein nikalna), `thiserror` (errors). Tests ke liye `assert_cmd`, `predicates`, `tempfile`. Exact versions `versions.lock.json` mein; aur koi dependency owner ki manzoori se.
- **D-04 Profile Lazmi:** P0 mein `--profile` dena lazmi; invoice se khud andaza nahin. Na diya to exit 2.
- **D-05 Masking By Value:** invoice ke hassas fields (section `03-security-architecture.md`) ki values memory mein nikal kar har output (text, JSON, stderr) mein `***` se badli jati hain. Default on; `--show-values` sirf local.
- **D-06 Rules Cache:** `einvoice-validator` ka `RuleSetCache` default folder; `ISPAN_RULES_DIR` se badla ja sake. `ispan check` kabhi khud download nahin karta; rules na hon to exit 5.
- **D-07 Test Data:** OpenPeppol ki official test files repo mein commit nahin (license `Pending`); CI mein pinned commit se download. Repo mein sirf hamari banayi hui farzi invoices.
- **D-08 Engineering Rules:** "Engineering Rules: Locked (Console 0.2.11)"; CLI par login, API, database, files, email aur mobile wale hisse `Not applicable`; Security (dependencies, GitHub Actions, secrets), Testing aur Observability (logs mein data nahin) laagu.

## Consequences

- PRD aur architecture P0 ke baad dobara khulenge; P0 ka code throwaway nahin, lekin Phase 1 us ka dhancha badal sakta hai.
- P0 ke liye gap-finder `phase` (P0-00) Codex code se pehle chalata hai.
- `default-features = false` ki wajah se EN16931 akela (built-in CEN) P0 mein nahin; Phase 1 mein feature `cen-ubl`/`cen-cii` aur EUPL notice ke saath.
- Har nayi dependency ke license ki jaanch `cargo deny` se P0-01 mein.
