Document Status: In Use (2026-12-22)

# InvoiceSpan ki haalat

## Abhi (2026-12-23, `0.3.0` public)

- **Ho gaya:** CLI V1 aur W0 pages; Codex ki dono jaanchon ke nukte theek; release ke dason [faisle](../roadmap/phase-03-release-tayyari.md#owner-se-chahiye) owner ne manzoor kiye; asal Mac par haath se test.
- **Website:** naya design Marigold, "Rang 1", saare pages par (owner, 2026-12-22).
- **Public:** [GitHub release 0.3.0](https://github.com/hafizahmedzia/invoicespan/releases/tag/0.3.0), `production` branch, aur website `invoicespan.ahmedzia.cc` (Cloudflare Pages).
- **Baqi:** "Immutable releases" chalu karna; Impressum ka sawal; Windows par haath se test; briefs, reports aur repo-map ko private karna. Neeche ka hissa pichla record hai.

## Phase 1 · CLI V1 (2026-12-22, `development` mein merge, `0.1.0`)

- **Ho gaya:** engine test 35,347 files par, ghalat PASS 0 aur ghalat reject 0 ([report](../reports/claude-engine-test-v1-2026-12-22.md)); PRD aur architecture ka V1 hissa; [roadmap](../roadmap/phase-01-roadmap.md); [gap-finder](../reports/gap-finder-architecture-2026-12-22.md).
- **Lock:** owner ne 2026-12-22 ko [ADR-008](../decisions/ADR-008-cli-v1.md), "Product Baseline v1" aur "Architecture Baseline v1" manzoor kiye. V1-01 se V1-13 `development` mein hain ([report](../reports/claude-cli-v1-2026-12-22.md)). Codex ki [jaanch](../briefs/codex-cli-v1-review-2026-12-22.md) aur GitHub CI (macOS Intel aur Windows ka pehla run wahin) baqi.
- **Naya daaira (owner, 2026-12-22; [ADR-010](../decisions/ADR-010-cli-v1-poora.md)):** support report (V1-11), akela EN16931 (V1-12) aur CII (V1-13, [engine test](../reports/claude-engine-test-cii-2026-12-22.md)) bane. Release OpenPeppol ke jawab ka intezar nahin karegi (jawab nahin aaya, ijazat nahin di); neeche ki "Rok" is had tak khatam. Un ki koi file repo ya binary mein nahin.

## Phase 2 · Wazahat Pages (2026-12-22, `development` mein merge, `0.2.0`)

- **Ho gaya:** W0-01, CLI ke poore data par 737 rule pages ([report](../reports/claude-w0-wazahat-pages-2026-12-22.md)). Public nahin.
- **Baqi:** Codex ki [jaanch](../briefs/codex-w0-review-2026-12-22.md), phir W0-02 (public deploy) owner ki alag haan se.

**Branches:** sirf `development` aur `production` ([ADR-011](../decisions/ADR-011-do-branches.md)).

Aakhri update 2026-12-17, Codex · `0.0.28`. Phase 0 ka prototype mukammal hai. Claude ki docs [0.0.27 mein merge huin](https://github.com/hafizahmedzia/invoicespan/commit/b304729e1f3e0d3b08c3ee34bcd20406084df695). [CI ki paanchon jobs](https://github.com/hafizahmedzia/invoicespan/actions/runs/50083828461) pass hain. [P0X-06 se P0X-17](../reports/codex-p0-build-2026-12-17.md#findings) ke 12 hal code se dobara milaye aur band kiye.

## Maujooda faisle

Phases ab [ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md) ke mutabiq hain (0 P0, 1 CLI V1, 2 W0, 3 Release, 4 W1 Deferred, 5 Hosted API Deferred).

- **Phase 1** ban chuka (upar). Batch A ki 10 teamon se rabtay ke liye owner ki haan baqi hai. [Issue #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) ka jawab Pending hai.
- **Phase 2** ke pages ban chuke (upar). Public karne ke liye owner ki alag haan chahiye. [W0 ki shartein](../roadmap/master-roadmap.md#phase-2-wazahat-pages-w0) dekhein.
- **Phase 3** Release hai.

## Pichla record

Aakhri update 2026-12-17, Codex. [P0-06 · 0.0.25](../reports/codex-p0-build-2026-12-17.md). 0.0.24 ki paanch jobs pass. Audit mein 0 Blocker, 5 hal aur P0X-06–17 Claude ke liye. [5406a33 ki CI](https://github.com/hafizahmedzia/invoicespan/actions/runs/50079523988) pehli koshish mein 5/5 pass. Tests 1–8 aur Break-It ki 17/17 rows local aur CI par jaanchi gayin. Phase 0 ka technical prototype mukammal hai. License, demand aur #57 Pending. Bahari pilot ruka hai.

Aakhri update 2026-12-17, Codex. [P0-05 · 0.0.24](../reports/codex-p0-build-2026-12-17.md). 0.0.23 ki paanch jobs pass. Farzi samples 24/24, saaf install aur README 5/5 pass. CI misaal ka folder 2 pass, 22 fail hai.

Aakhri update 2026-12-17, Codex. [P0-04 · 0.0.23](../reports/codex-p0-build-2026-12-17.md). P0-03a ki chaar CI jobs pass. Loader, JSON, text aur coverage mein 22 IDs aur 43 BT/BG links local pass. Claude ki files wahi hain.

Aakhri update 2026-12-17, Codex. [P0-03a · 0.0.22](../reports/codex-p0-build-2026-12-17.md). Fetch ki mehfooz wajah aur sirf network par dobara koshish tayyar. Local checks pass. Dono pichle tags ki CI hari.

- **Marhala** — Phase 0. [P0-03](../reports/codex-p0-build-2026-12-15.md#p0-03--0019--15-december-2026) (`0.0.19`) tak Codex ka kaam GitHub par hara. Claude ka P0-04a pehla round tayyar: 22 fatal rules ki wazahat aur BT map, har ID official 3.0.22 rules se jaanchi ([report](../reports/claude-p0-04a-explanations-2026-12-15.md)).
- **Ho chuka** — Docs ki chaar jaanchein: [P0-00](../reports/codex-p0-gap-finder-2026-12-14.md) (18), [P0-00b](../reports/codex-p0-gap-recheck-2026-12-14.md) (7), [P0-00d](../reports/codex-p0r-recheck-2026-12-14.md) (4) aur [P0-00f](../reports/codex-p0s-recheck-2026-12-14.md) (`0.0.14`, 0 findings). Har round ke baad Claude ka hal (`0.0.9`, `0.0.11`, `0.0.13`).
- **Owner ke faisle** — Saaton sawal aur "P0 Build Approved" manzoor (2026-12-14), [ADR-005](../decisions/ADR-005-p0-owner-faisle.md) mein darj (`0.0.15`). Docs ke labels `Approved`.
- **OpenPeppol** — 2026-12-15 ko owner ki hidayat par Gmail se OpenPeppol ko [license email](../briefs/owner-openpeppol-license-email-2026-12-14.md) ek baar bheji. Sent mein tasdeeq hui. Jawab ka intezar hai.
- **P0 ki mukammal brief** — Owner ki hidayat (2026-12-15) par Phase 0 ka baqi sara kaam ek [brief](../briefs/codex-p0-final-2026-12-15.md) mein: Codex goal mode mein P0-03a (CI fetch ki nakami), P0-04 (wazahat loader), P0-05 (README, CI misaal, farzi samples) aur P0-06 (aakhri audit) ek ke baad ek.
- **Demand test hafta 1** (2026-12-15) — 8 German teams shortlist ki gayin. Manzoor 6 teamon ko research paigham bheja aur sab ki tasdeeq hui. Abhi koi baat-cheet tay nahin hui. Rabta record ab is public repo mein nahin (owner, 2026-12-22); owner ke private Console mein hai.
- **Demand test doosra round** (2026-12-15) — Batch A ke 10 candidates shortlist mein hain. Rabtay se pehle owner ki manzoori baqi hai.
- **Rok** — Bahari pilot (hafta 3) OpenPeppol ke jawab tak nahin. OpenPeppol files repo ya binary mein nahin.
- **Upstream** — Peppol 3.1.0 ka [issue #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) owner ne 2026-12-14 ko post kiya. Jawab ka intezar.
