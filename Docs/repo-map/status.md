Document Status: In Use (2026-12-17)

# InvoiceSpan ki haalat

Aakhri update 2026-12-17, Claude (branch `claude/project-thread-f0byeu`, version merge par). Owner ne Phase 1 aur 2 ka build demand ke jawab ke baghair manzoor kiya ([ADR-008](../decisions/ADR-008-phase-1-2-build-demand-gate-ke-baghair.md)). PRD aur architecture ke V1 hisse, [phase-01](../roadmap/phase-01-roadmap.md) aur [phase-02](../roadmap/phase-02-roadmap.md) roadmaps aur Codex ki ek [goal-mode brief](../briefs/codex-p1-p2-2026-12-17.md) tayyar; sab "Ready for owner lock". Owner ke sawal: S-1 lean V1 scope, S-2 Peppol 3.1.0 ka engine raasta, S-3 `astro` dependency ([PRD section 6](../prd/01-prd.md#6-sawal-phase-1-ke-lock-se-pehle-owner)). Codex abhi kuch nahin chala raha. Agla: owner ke jawab aur lock, merge (`0.0.30`), phir Codex brief (`0.0.31` se).

## Maujooda faisle

Phases ab [ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md) ke mutabiq hain (0 P0, 1 CLI V1, 2 W0, 3 Release, 4 W1 Deferred, 5 Hosted API Deferred).

- **Phase 1** ka build `Approved` (owner, 2026-12-17, [ADR-008](../decisions/ADR-008-phase-1-2-build-demand-gate-ke-baghair.md)); demand gate hat gayi. Scope aur docs "Ready for owner lock" (S-1 se S-3). Peppol 3.1.0 engine mein nahin; [issue #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) par 2026-12-17 tak koi jawab nahin (S-2). OpenPeppol ki license wazahat tak bahari pilot ruka hai.
- **Phase 2** (W0) Phase 1 ke saath banega ([phase-02](../roadmap/phase-02-roadmap.md)); sirf local build. Public deploy owner ki alag haan se.
- **Phase 3** Release hai.

## Pichla record

Aakhri update 2026-12-17, Codex · `0.0.28`. Phase 0 ka prototype mukammal hai. Claude ki docs [0.0.27 mein merge huin](https://github.com/hafizahmedzia/invoicespan/commit/b304729e1f3e0d3b08c3ee34bcd20406084df695). [CI ki paanchon jobs](https://github.com/hafizahmedzia/invoicespan/actions/runs/50083828461) pass hain. [P0X-06 se P0X-17](../reports/codex-p0-build-2026-12-17.md#findings) ke 12 hal code se dobara milaye aur band kiye.

Aakhri update 2026-12-17, Codex. [P0-06 · 0.0.25](../reports/codex-p0-build-2026-12-17.md). 0.0.24 ki paanch jobs pass. Audit mein 0 Blocker, 5 hal aur P0X-06–17 Claude ke liye. [5406a33 ki CI](https://github.com/hafizahmedzia/invoicespan/actions/runs/50079523988) pehli koshish mein 5/5 pass. Tests 1–8 aur Break-It ki 17/17 rows local aur CI par jaanchi gayin. Phase 0 ka technical prototype mukammal hai. License, demand aur #57 Pending. Bahari pilot ruka hai.

Aakhri update 2026-12-17, Codex. [P0-05 · 0.0.24](../reports/codex-p0-build-2026-12-17.md). 0.0.23 ki paanch jobs pass. Farzi samples 24/24, saaf install aur README 5/5 pass. CI misaal ka folder 2 pass, 22 fail hai.

Aakhri update 2026-12-17, Codex. [P0-04 · 0.0.23](../reports/codex-p0-build-2026-12-17.md). P0-03a ki chaar CI jobs pass. Loader, JSON, text aur coverage mein 22 IDs aur 43 BT/BG links local pass. Claude ki files wahi hain.

Aakhri update 2026-12-17, Codex. [P0-03a · 0.0.22](../reports/codex-p0-build-2026-12-17.md). Fetch ki mehfooz wajah aur sirf network par dobara koshish tayyar. Local checks pass. Dono pichle tags ki CI hari.

- **Marhala** — Phase 0. [P0-03](../reports/codex-p0-build-2026-12-15.md#p0-03--0019--15-december-2026) (`0.0.19`) tak Codex ka kaam GitHub par hara. Claude ka P0-04a pehla round tayyar: 22 fatal rules ki wazahat aur BT map, har ID official 3.0.22 rules se jaanchi ([report](../reports/claude-p0-04a-explanations-2026-12-15.md)).
- **Ho chuka** — Docs ki chaar jaanchein: [P0-00](../reports/codex-p0-gap-finder-2026-12-14.md) (18), [P0-00b](../reports/codex-p0-gap-recheck-2026-12-14.md) (7), [P0-00d](../reports/codex-p0r-recheck-2026-12-14.md) (4) aur [P0-00f](../reports/codex-p0s-recheck-2026-12-14.md) (`0.0.14`, 0 findings). Har round ke baad Claude ka hal (`0.0.9`, `0.0.11`, `0.0.13`).
- **Owner ke faisle** — Saaton sawal aur "P0 Build Approved" manzoor (2026-12-14), [ADR-005](../decisions/ADR-005-p0-owner-faisle.md) mein darj (`0.0.15`). Docs ke labels `Approved`.
- **OpenPeppol** — 2026-12-15 ko owner ki hidayat par Gmail se OpenPeppol ko [license email](../briefs/owner-openpeppol-license-email-2026-12-14.md) ek baar bheji. Sent mein tasdeeq hui. Jawab ka intezar hai.
- **P0 ki mukammal brief** — Owner ki hidayat (2026-12-15) par Phase 0 ka baqi sara kaam ek [brief](../briefs/codex-p0-final-2026-12-15.md) mein: Codex goal mode mein P0-03a (CI fetch ki nakami), P0-04 (wazahat loader), P0-05 (README, CI misaal, farzi samples) aur P0-06 (aakhri audit) ek ke baad ek.
- **Demand test hafta 1** (2026-12-15) — 8 German teams shortlist ki gayin. Manzoor 6 teamon ko research paigham bheja aur sab ki tasdeeq hui. Abhi koi baat-cheet tay nahin hui. [Rabta record](../reports/demand-outreach-2026-12-15.md).
- **Demand test doosra round** (2026-12-15) — Batch A ke 10 candidates shortlist mein hain. Rabtay se pehle owner ki manzoori baqi hai.
- **Rok** — Bahari pilot (hafta 3) OpenPeppol ke jawab tak nahin. OpenPeppol files repo ya binary mein nahin.
- **Upstream** — Peppol 3.1.0 ka [issue #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) owner ne 2026-12-14 ko post kiya. Jawab ka intezar.
