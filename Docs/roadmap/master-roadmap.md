Document Status: Draft (2026-12-14; 2026-12-22 Phase 1 `Approved`, [ADR-008](../decisions/ADR-008-cli-v1.md); 2026-12-17 phases ki nayi tarteeb, [ADR-006](../decisions/ADR-006-phase-3-hatana.md) aur [ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md)). Phases ki tarteeb Stage 8 par owner manzoor karenge; abhi P0 aur Phase 1 `Approved`.

# Master Roadmap

## Current Position

- **2026-12-22:** owner ne (chat) kaha ke CLI V1 aur W0 wazahat pages abhi, do alag Claude sessions mein banen, demand test ka intezar kiye baghair. Phase 1 ka [engine test](../reports/claude-engine-test-v1-2026-12-22.md) aur [phase-01 roadmap](phase-01-roadmap.md) tayyar; owner ne isi din "Product Baseline v1 — Locked" aur "Architecture Baseline v1 — Locked" diye. Active phase: Phase 1. Us ka code `claude/cli-v1` par ban gaya (V1-01 se V1-13; support report, EN16931 akela aur CII owner ke usi din barhaye hue daaire se, [ADR-010](../decisions/ADR-010-cli-v1-poora.md)). Ab Codex ki jaanch ([brief](../briefs/codex-cli-v1-review-2026-12-22.md)), phir merge, push aur GitHub CI (macOS Intel aur Windows wahin). Neeche ki lines Phase 0 ka record hain.
- **Marhala:** Product design `Approved` (2026-12-14). Owner ki ijazat se Phase 0 (demand prototype P0) Stage 4–8 ke lock se pehle ([ADR-004](../decisions/ADR-004-p0-prototype.md)).
- **Active phase:** Phase 0, [phase-00-roadmap](phase-00-roadmap.md).
- **Active brief:** [codex-p0-build-2026-12-14](../briefs/codex-p0-build-2026-12-14.md).
- **Rok:** D-01–D-08 `Agreed` (owner, 2026-12-14). P0-00 gap-finder (`0.0.8`), Claude ka hal (`0.0.9`), Codex ki dobara jaanch (`0.0.10`, 7 naye findings) Claude ka hal (`0.0.11`), Codex ki P0-00d (`0.0.12`, 4 findings) aur Claude ka hal (`0.0.13`) ho chuke; Codex ki P0-00f (`0.0.14`) mein 0 findings. Owner ne saaton sawal aur "P0 Build Approved" manzoor kiye (2026-12-14, [ADR-005](../decisions/ADR-005-p0-owner-faisle.md)); ab Codex P0-01 se code. Bahari pilot (hafta 3) OpenPeppol ke jawab ka intezar ab nahin karta (ADR-010 B).
- **Demand test:** hafta 1–2 P0 ke build ke saath shuru (`Approved`, ADR-005 F-05; [PRD](../prd/01-prd.md#demand-test-ka-calendar-p0g-12)); 5 German teams se rabta aur tareekhein owner.
- **P0 ke baad:** Stage 4–8 (PRD final, lock, architecture lock, roadmap) aur Phase 1. Demand test ki shart 2026-12-22 ko shuru karne ke liye hati.

## Phases

| Phase | Kya | Version | Start gate | Label |
| --- | --- | --- | --- | --- |
| 0 Demand Prototype (P0) | `ispan check` sirf Peppol 3.0.22 UBL Invoice, text/JSON, exit codes, masking, ~20 wazahatein, CI misaal | `0.0.x` | P0 ijazat aur D-01–D-08 (ho chuke); code ke liye P0-00 ke baad owner ki haan | `Approved` (P0) |
| 1 CLI V1 | [phase-01](phase-01-roadmap.md): Peppol 3.0.22 aur 3.1.0, XRechnung 3.0.2, EN16931 akela (UBL Invoice, Credit Note; XRechnung aur EN16931 par CII bhi), compare, support report, rules update/use, har fatal rule ki wazahat, binaries ka build | `0.1.0` se | "Product Baseline v1 — Locked", "Architecture Baseline v1 — Locked" (demand test ki shart owner ne 2026-12-22 ko hatayi) | `Approved` (owner, 2026-12-22; ADR-008) |
| 2 Wazahat Pages (W0) | Sirf static wazahat pages: har wazahat wale rule ID ka page, invoice upload ya engine nahin; neeche [Wazahat Pages](#phase-2-wazahat-pages-w0) | Repo ka agla khaali tag (Phase 1 se pehle bhi aa sakta hai) | P0-06 ke baad; public deploy owner ki alag haan se | `Approved` (owner, 2026-12-17) |
| 3 Release | `development` par aakhri jaanch, production, privacy test, license review, release. [Tayyari](phase-03-release-tayyari.md) likhi hui, manzoori baqi | `1.0.0` tak | Gap Finder `release`, Production Checklist | `Candidate` |
| 4 Browser Checker (W1) | Browser mein invoice ki jaanch (WASM, invoice browser se bahar nahin) | Abhi nahin | Sirf jab demand kamyab ho, aur owner ki haan | `Deferred` |
| 5 Hosted API | Owner ka server | Abhi nahin | Sirf jab demand barhe; naya design aur us waqt ki ADR | `Deferred` |

Phases ki yeh tarteeb owner ne 2026-12-17 ko di ([ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md)). Phase 4 aur 5 ke liye abhi koi unit nahin; un ka record neeche [Mo'akhar Kaam](#moakhar-kaam-phase-4-aur-5) mein.

## CLI V1 Ki Tajweez

`Approved` (owner, 2026-12-22). Ab yeh [phase-01 roadmap](phase-01-roadmap.md) aur [ADR-008](../decisions/ADR-008-cli-v1.md) mein tafseel se hai; support report, EN16931 akela aur CII bhi V1 mein ([ADR-010](../decisions/ADR-010-cli-v1-poora.md)).

- **Pehle (lean V1):** Peppol 3.1.0 (lazmi 2027-02-22) aur `--compare` 3.0.22 se 3.1.0; Credit Note; XRechnung 3.0.2 UBL (German pehle users); har supported profile ke fatal rules ki wazahat; GitHub Releases par tayyar binaries (aaj tester ko Rust 1.100.1 aur `cargo install --git` chahiye).
- **Baad mein:** ZUGFeRD aur Factur-X PDF, crates.io, SARIF, German.
- **Shart:** demand test ki shart shuru ke liye hat gayi (owner, 2026-12-22); neeche "Jawab na aaye" ka Phase 1 wala hissa ab laagu nahin.

## Phase 2: Wazahat Pages (W0)

`Approved` (owner, 2026-12-17: "Wazahat pages manzoor"). Wajah, sources aur naap: [report](../reports/claude-web-checker-tajweez-2026-12-17.md).

**Haalat (2026-12-22):** W0-01 (site, pages, checks) `development` mein merge (`0.2.0`); Codex ki jaanch baqi. W0-02 (public deploy) owner ki alag haan par. Tafseel: [phase-02-roadmap](phase-02-roadmap.md).

- **Host:** `invoicespan.ahmedzia.cc` (owner ka khayal, `Candidate`), Cloudflare Pages, muft. Server, Tunnel ya database nahin.
- **W0 Wazahat pages (2 units):** har wazahat wale rule ID ka ek static page (field, wajah, fix ka ishara), sirf hamara Apache-2.0 matn `rules-pack/explanations/` se; CLI install ki guide ka link. Koi invoice upload nahin, koi engine nahin, koi OpenPeppol file nahin. Kab: P0-06 ke baad, demand ke jawab ke intezar mein bhi. Build manzoor; public deploy (Pages aur subdomain) owner ki alag haan ke baad.
- **Jawab na aaye:** 2027-01-09 tak (German chhuttiyon ki wajah se) koi jawab na ho to Phase 1 ka bara build nahin; owner ki manzoori se Batch A rabta, W0 aur aasan install se 4 hafte inbound naap; phir faisla (PRD: "sirf wazahat layer").

## Mo'akhar Kaam (Phase 4 Aur 5)

`Deferred` ([ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md)). Sirf record; abhi koi unit nahin.

- **Phase 4, W1 Browser checker (andaza 6 units):** sirf Peppol 3.0.22 UBL Invoice (ya us waqt ka supported version), file browser mein WASM se check, CLI jaisi report aur wazahat. Rules user ka browser official source se khud laye; hamari site OpenPeppol files serve na kare. Shart: demand kamyab ho, OpenPeppol ka license jawab aa chuka ho, aur owner ki haan. Tahqeeq aur naap: [report](../reports/claude-web-checker-tajweez-2026-12-17.md), [architecture](../architecture/01-system-architecture.md#aage-phase-4-browser-checker-w1-deferred).
- **Phase 5, Hosted API:** owner ka server. Shart: demand barhe aur owner ki haan; tab naya design aur ADR (license, server, privacy). Purana design ([ADR-006](../decisions/ADR-006-phase-3-hatana.md) se pehle wala) us waqt ka hukm nahin.
