Document Status: In Use (2026-12-14).

# InvoiceSpan Docs

| Kya | Kahan |
| --- | --- |
| Product design (Approved, record) | [prd/00-product-design.md](prd/00-product-design.md) |
| PRD (Locked, Product Baseline v1) | [prd/01-prd.md](prd/01-prd.md) se `05` tak |
| Architecture (Locked, Architecture Baseline v1) | [architecture/](architecture/01-system-architecture.md) `00`–`05` |
| Jaanch ka saboot aur us ki hudood | [architecture/validation-evidence.md](architecture/validation-evidence.md) |
| Faisle (ADR) | [decisions/README.md](decisions/README.md) |
| Roadmap aur Current Position | [roadmap/master-roadmap.md](roadmap/master-roadmap.md), [phase-00](roadmap/phase-00-roadmap.md), [phase-01](roadmap/phase-01-roadmap.md), [release ki tayyari](roadmap/phase-03-release-tayyari.md) (`Draft`) |
| Andarooni kaam: `briefs/`, `reports/`, `repo-map/` | Baad mein public repo se bahar jayenge, is liye baqi docs un ka link nahin dete |

## Kaunsi File Faisla Karti Hai

1. **Owner ki baat** (chat ya `handoff.md` ki "Tay Ho Chuka") sab se upar.
2. **ADRs** (`Accepted`/`Agreed` faisle). Purana ADR badla nahin jata; nayi direction = nayi ADR, purani ki Status line mein sirf "badla: ADR-NNN" ka note.
3. **PRD `01`–`05`** (scope, qaiday, flows, pages) aur **architecture `00`–`05`** (technical contract). Product design ab sirf record hai; takraao ho to owner ko batao.
4. **Roadmap** (`In Use`): units aur tests.
5. **Briefs, reports, handoff:** hidayat ya record, khud sach ka source nahin.

**P0 ke code ki ijazat (P0G-15):** PRD aur architecture abhi `Draft` hain, jo Console ke mutabiq khud implementation ki ijazat nahin dete. P0 ke liye ijazat yeh hai: [ADR-004](decisions/ADR-004-p0-prototype.md) D-01–D-08 (`Agreed`) + [phase-00 roadmap](roadmap/phase-00-roadmap.md) + architecture ke woh hisse jo phase-00 ke units mein link hain, **aur** owner ki alag haan "P0 Build Approved" (mil gayi, 2026-12-14, [ADR-005](decisions/ADR-005-p0-owner-faisle.md)). Draft files ki V1/Phase 1 baatein (compare, support report, doosre profiles) P0 ka hukm nahin. Poore PRD/architecture ka lock Phase 1 se pehle: mil gaya (owner, 2026-12-22, [ADR-008](decisions/ADR-008-cli-v1.md)); ab Phase 1 ke units ki ijazat isi se hai.

**Update ka qaida:** jaari haalat (kya chal raha, kis ka intezar, issue ka jawab) sirf `repo-map/status.md` aur `handoff.md` mein; ADR aur PRD mein sirf faisle. Har file ka `Document Status` pehli line par.
