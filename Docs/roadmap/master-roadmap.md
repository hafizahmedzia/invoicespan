Document Status: Draft (2026-12-14; 2026-12-17 phases ki nayi tarteeb, [ADR-006](../decisions/ADR-006-phase-3-hatana.md) aur [ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md)). Phases ki tarteeb Stage 8 par owner manzoor karenge; abhi sirf P0 `Approved`.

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
| 2 Wazahat Pages (W0) | Sirf static wazahat pages: har wazahat wale rule ID ka page, invoice upload ya engine nahin; neeche [Wazahat Pages](#phase-2-wazahat-pages-w0) | Repo ka agla khaali tag (Phase 1 se pehle bhi aa sakta hai) | P0-06 ke baad; public deploy owner ki alag haan se | `Approved` (owner, 2026-12-17) |
| 3 Release | Staging, production, privacy test, license review, release | `1.0.0` tak | Gap Finder `release`, Production Checklist | `Candidate` |
| 4 Browser Checker (W1) | Browser mein invoice ki jaanch (WASM, invoice browser se bahar nahin) | Abhi nahin | Sirf jab demand kamyab ho, aur owner ki haan | `Deferred` |
| 5 Hosted API | Owner ka server | Abhi nahin | Sirf jab demand barhe; naya design aur us waqt ki ADR | `Deferred` |

Phases ki yeh tarteeb owner ne 2026-12-17 ko di ([ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md)). Phase 4 aur 5 ke liye abhi koi unit nahin; un ka record neeche [Mo'akhar Kaam](#moakhar-kaam-phase-4-aur-5) mein.

## CLI V1 Ki Tajweez

`Proposed` (Claude, 2026-12-17). Asal target CLI hai; owner ka sawal tha ke jawab aane tak V1 kitna rakhein. PRD ka V1 table badla nahin; yeh tarteeb Stage 4–8 par owner tay karenge.

- **Pehle (lean V1):** Peppol 3.1.0 (lazmi 2027-02-22) aur `--compare` 3.0.22 se 3.1.0; Credit Note; XRechnung 3.0.2 UBL (German pehle users); har supported profile ke fatal rules ki wazahat; GitHub Releases par tayyar binaries (aaj tester ko Rust 1.100.1 aur `cargo install --git` chahiye).
- **Baad mein:** CII/ZUGFeRD, support report, crates.io, SARIF, German.
- **Shart:** demand test ki shart ([PRD](../prd/01-prd.md#4-kamyabi-ka-naap)); jawab na aaye to neeche "Jawab na aaye" wala raasta.

## Phase 2: Wazahat Pages (W0)

`Approved` (owner, 2026-12-17: "Wazahat pages manzoor"). Wajah, sources aur naap: [report](../reports/claude-web-checker-tajweez-2026-12-17.md).

**Haalat (2026-12-22):** W0-01 (site, pages, checks) `claude/w0-wazahat-pages` par ban chuka; Codex ki jaanch aur merge baqi. W0-02 (public deploy) owner ki alag haan par. Tafseel: [phase-02-roadmap](phase-02-roadmap.md).

- **Host:** `invoicespan.ahmedzia.cc` (owner ka khayal, `Candidate`), Cloudflare Pages, muft. Server, Tunnel ya database nahin.
- **W0 Wazahat pages (2 units):** har wazahat wale rule ID ka ek static page (field, wajah, fix ka ishara), sirf hamara Apache-2.0 matn `rules-pack/explanations/` se; CLI install ki guide ka link. Koi invoice upload nahin, koi engine nahin, koi OpenPeppol file nahin. Kab: P0-06 ke baad, demand ke jawab ke intezar mein bhi. Build manzoor; public deploy (Pages aur subdomain) owner ki alag haan ke baad.
- **Jawab na aaye:** 2027-01-09 tak (German chhuttiyon ki wajah se) koi jawab na ho to Phase 1 ka bara build nahin; owner ki manzoori se Batch A rabta, W0 aur aasan install se 4 hafte inbound naap; phir faisla (PRD: "sirf wazahat layer").

## Mo'akhar Kaam (Phase 4 Aur 5)

`Deferred` ([ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md)). Sirf record; abhi koi unit nahin.

- **Phase 4, W1 Browser checker (andaza 6 units):** sirf Peppol 3.0.22 UBL Invoice (ya us waqt ka supported version), file browser mein WASM se check, CLI jaisi report aur wazahat. Rules user ka browser official source se khud laye; hamari site OpenPeppol files serve na kare. Shart: demand kamyab ho, OpenPeppol ka license jawab aa chuka ho, aur owner ki haan. Tahqeeq aur naap: [report](../reports/claude-web-checker-tajweez-2026-12-17.md), [architecture](../architecture/01-system-architecture.md#aage-phase-4-browser-checker-w1-deferred).
- **Phase 5, Hosted API:** owner ka server. Shart: demand barhe aur owner ki haan; tab naya design aur ADR (license, server, privacy). Purana design ([ADR-006](../decisions/ADR-006-phase-3-hatana.md) se pehle wala) us waqt ka hukm nahin.
