Document Status: In Use (2026-12-14).

# InvoiceSpan Docs

| Kya | Kahan |
| --- | --- |
| Product design (Approved, record) | [prd/00-product-design.md](prd/00-product-design.md) |
| PRD (Draft, P0 ki had tak) | [prd/01-prd.md](prd/01-prd.md) se `05` tak |
| Architecture (Draft, P0) | [architecture/](architecture/01-system-architecture.md) `00`–`05` |
| Faisle (ADR) | [decisions/README.md](decisions/README.md) |
| Roadmap aur Current Position | [roadmap/master-roadmap.md](roadmap/master-roadmap.md), [phase-00](roadmap/phase-00-roadmap.md), [phase-01](roadmap/phase-01-roadmap.md), [phase-02](roadmap/phase-02-roadmap.md) |
| Agents ki briefs | [briefs/](briefs/) |
| Agents ki reports | [reports/](reports/) |
| Haalat, handoff, sach ka owner | [repo-map/](repo-map/status.md) |

## Kaunsi File Faisla Karti Hai

1. **Owner ki baat** (chat ya `handoff.md` ki "Tay Ho Chuka") sab se upar.
2. **ADRs** (`Accepted`/`Agreed` faisle). Purana ADR badla nahin jata; nayi direction = nayi ADR, purani ki Status line mein sirf "badla: ADR-NNN" ka note.
3. **PRD `01`–`05`** (scope, qaiday, flows, pages) aur **architecture `00`–`05`** (technical contract). Product design ab sirf record hai; takraao ho to owner ko batao.
4. **Roadmap** (`In Use`): units aur tests.
5. **Briefs, reports, handoff:** hidayat ya record, khud sach ka source nahin.

**P0 ke code ki ijazat (P0G-15):** PRD aur architecture abhi `Draft` hain, jo Console ke mutabiq khud implementation ki ijazat nahin dete. P0 ke liye ijazat yeh hai: [ADR-004](decisions/ADR-004-p0-prototype.md) D-01–D-08 (`Agreed`) + [phase-00 roadmap](roadmap/phase-00-roadmap.md) + architecture ke woh hisse jo phase-00 ke units mein link hain, **aur** owner ki alag haan "P0 Build Approved" (mil gayi, 2026-12-14, [ADR-005](decisions/ADR-005-p0-owner-faisle.md)). Draft files ki V1/Phase 1 baatein (compare, support report, doosre profiles) P0 ka hukm nahin. Poore PRD/architecture ka lock Phase 1 se pehle.

**Phase 1 aur 2 ke code ki ijazat:** [ADR-008](decisions/ADR-008-phase-1-2-build-demand-gate-ke-baghair.md) + [phase-01](roadmap/phase-01-roadmap.md)/[phase-02](roadmap/phase-02-roadmap.md) + PRD aur architecture par "Locked" (owner, S-1 aur S-3 ke jawab ke baad). Brief: [codex-p1-p2-2026-12-17](briefs/codex-p1-p2-2026-12-17.md).

**Update ka qaida:** jaari haalat (kya chal raha, kis ka intezar, issue ka jawab) sirf `repo-map/status.md` aur `handoff.md` mein; ADR aur PRD mein sirf faisle. Har file ka `Document Status` pehli line par.
