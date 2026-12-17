Document Status: Draft (2026-12-14; 2026-12-17 phases ki nayi tarteeb, [ADR-006](../decisions/ADR-006-phase-3-hatana.md), [ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md) aur [ADR-008](../decisions/ADR-008-phase-1-2-build-demand-gate-ke-baghair.md)). Phase 0 mukammal; Phase 1 aur 2 ka build `Approved` (owner, 2026-12-17), scope ka lock S-1 se S-3 par.

# Master Roadmap

## Current Position

- **Marhala:** Phase 0 mukammal (P0-06 `0.0.25`, fixes `0.0.27`/`0.0.28`, CI 5/5 hara). Owner ne Phase 1 aur 2 ka build demand ke jawab ke baghair manzoor kiya (2026-12-17, [ADR-008](../decisions/ADR-008-phase-1-2-build-demand-gate-ke-baghair.md)).
- **Agla:** [phase-01-roadmap](phase-01-roadmap.md) aur [phase-02-roadmap](phase-02-roadmap.md), brief [codex-p1-p2-2026-12-17](../briefs/codex-p1-p2-2026-12-17.md). PRD aur architecture "Ready for owner lock"; Codex ka code owner ke S-1 aur S-3 ke jawab aur lock ke baad. S-2 (Peppol 3.1.0 ka engine raasta) sirf P1-05 rokta hai.
- **Bahar ka rabta aur pilot:** OpenPeppol license ke jawab aur Phase 3 ke gates par; demand ke jawab ab sirf Phase 3 (release) ke faisle ke liye.

## Phases

| Phase | Kya | Version | Start gate | Label |
| --- | --- | --- | --- | --- |
| 0 Demand Prototype (P0) | `ispan check` sirf Peppol 3.0.22 UBL Invoice, text/JSON, exit codes, masking, ~20 wazahatein, CI misaal | `0.0.x` | P0 ijazat aur D-01–D-08 (ho chuke); code ke liye P0-00 ke baad owner ki haan | `Approved` (P0) |
| 1 CLI V1 (lean) | Peppol 3.0.22 + Credit Note, XRechnung 3.0.2 UBL, Peppol 3.1.0 aur compare (S-2), har supported profile ke fatal rules ki wazahat, CI mein binaries; [phase-01-roadmap](phase-01-roadmap.md) | Repo ke agle khaali tags (`0.0.x`); `0.1.0` Phase 3 mein | Owner ka S-1 jawab aur "Product/Architecture Baseline v1 — Locked"; demand gate nahin ([ADR-008](../decisions/ADR-008-phase-1-2-build-demand-gate-ke-baghair.md)) | `Approved` build (owner, 2026-12-17); scope `Ready for owner lock` |
| 2 Wazahat Pages (W0) | Sirf static wazahat pages: har wazahat wale rule ID ka page, invoice upload ya engine nahin; neeche [Wazahat Pages](#phase-2-wazahat-pages-w0) | Repo ke agle khaali tags; [phase-02-roadmap](phase-02-roadmap.md) | Phase 1 ke baad (P1-04 ki wazahat files par); `astro` ke liye S-3; public deploy owner ki alag haan se | `Approved` (owner, 2026-12-17) |
| 3 Release | Staging, production, privacy test, license review, release | `1.0.0` tak | Gap Finder `release`, Production Checklist | `Candidate` |
| 4 Browser Checker (W1) | Browser mein invoice ki jaanch (WASM, invoice browser se bahar nahin) | Abhi nahin | Sirf jab demand kamyab ho, aur owner ki haan | `Deferred` |
| 5 Hosted API | Owner ka server | Abhi nahin | Sirf jab demand barhe; naya design aur us waqt ki ADR | `Deferred` |

Phases ki yeh tarteeb owner ne 2026-12-17 ko di ([ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md)). Phase 4 aur 5 ke liye abhi koi unit nahin; un ka record neeche [Mo'akhar Kaam](#moakhar-kaam-phase-4-aur-5) mein.

## CLI V1 Ki Tajweez

`Ready for owner lock` (Claude, 2026-12-17; owner sawal S-1). Ab [PRD section 3](../prd/01-prd.md#3-v1--p0--baad-mein--nahin) aur [phase-01-roadmap](phase-01-roadmap.md) mein.

- **Pehle (lean V1):** Peppol 3.1.0 (lazmi 2027-02-22) aur `--compare` 3.0.22 se 3.1.0; Credit Note; XRechnung 3.0.2 UBL (German pehle users); har supported profile ke fatal rules ki wazahat; GitHub Releases par tayyar binaries (aaj tester ko Rust 1.100.1 aur `cargo install --git` chahiye).
- **Baad mein:** CII/ZUGFeRD, support report, crates.io, SARIF, German.
- **Shart:** demand gate hat gayi ([ADR-008](../decisions/ADR-008-phase-1-2-build-demand-gate-ke-baghair.md)); build "bana kar rakhna" hai, release Phase 3 mein.

## Phase 2: Wazahat Pages (W0)

`Approved` (owner, 2026-12-17: "Wazahat pages manzoor"). Wajah, sources aur naap: [report](../reports/claude-web-checker-tajweez-2026-12-17.md).

- **Host:** `invoicespan.ahmedzia.cc` (owner ka khayal, `Candidate`), Cloudflare Pages, muft. Server, Tunnel ya database nahin.
- **W0 Wazahat pages (units [phase-02-roadmap](phase-02-roadmap.md) mein):** har wazahat wale rule ID ka ek static page (field, wajah, fix ka ishara), sirf hamara Apache-2.0 matn `rules-pack/explanations/` se; CLI install ki guide ka link. Koi invoice upload nahin, koi engine nahin, koi OpenPeppol file nahin. Kab: P0-06 ke baad, demand ke jawab ke intezar mein bhi. Build manzoor; public deploy (Pages aur subdomain) owner ki alag haan ke baad.
- **Jawab na aaye:** ~~2027-01-09 tak jawab na ho to Phase 1 ka bara build nahin~~. [ADR-008](../decisions/ADR-008-phase-1-2-build-demand-gate-ke-baghair.md) ne yeh shart hata di: Phase 1 aur 2 ab bante hain; jawab sirf release (Phase 3) ke faisle ke liye.

## Mo'akhar Kaam (Phase 4 Aur 5)

`Deferred` ([ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md)). Sirf record; abhi koi unit nahin.

- **Phase 4, W1 Browser checker (andaza 6 units):** sirf Peppol 3.0.22 UBL Invoice (ya us waqt ka supported version), file browser mein WASM se check, CLI jaisi report aur wazahat. Rules user ka browser official source se khud laye; hamari site OpenPeppol files serve na kare. Shart: demand kamyab ho, OpenPeppol ka license jawab aa chuka ho, aur owner ki haan. Tahqeeq aur naap: [report](../reports/claude-web-checker-tajweez-2026-12-17.md), [architecture](../architecture/01-system-architecture.md#aage-phase-4-browser-checker-w1-deferred).
- **Phase 5, Hosted API:** owner ka server. Shart: demand barhe aur owner ki haan; tab naya design aur ADR (license, server, privacy). Purana design ([ADR-006](../decisions/ADR-006-phase-3-hatana.md) se pehle wala) us waqt ka hukm nahin.
