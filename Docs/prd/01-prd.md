Document Status: Draft (P0 ki had tak, 2026-12-14; 2026-12-17 hosted API hatayi, [ADR-006](../decisions/ADR-006-phase-3-hatana.md)). Phase 1 se pehle poora PRD aur "Product Baseline v1 — Locked" ([ADR-004](../decisions/ADR-004-p0-prototype.md)).

# InvoiceSpan — PRD

Bunyaad: [product design](00-product-design.md) (Approved record, owner, 2026-12-14). Scope, qaidon aur flows ka owner ab yeh PRD (`01`–`05`) hai ([source of truth](../repo-map/01-source-of-truth.md)). Agar yeh kisi Approved product design faisle se takraye to chupke se kisi ek ko na maano: Claude ko batao, owner faisla kare. Kya cheez P0 ka code chalane ki ijazat deti hai: [Docs README](../README.md#kaunsi-file-faisla-karti-hai).

## 1. Masla

German ERP/billing developers ki e-invoice (Peppol, XRechnung) reject hoti hai to validator ka error rule ID aur XPath deta hai, saaf wajah aur fix nahin. Developer ko rule file parh kar andaza lagana parta hai ([product design](00-product-design.md) section 2).

## 2. Log Aur Ilaqa

- **Pehla user:** German ERP/billing developers (`Approved`).
- **Ilaqa:** Germany aur EU; doosre mulk baad mein (`Approved`).
- **Roles:** R1 Developer, R2 CI, R3 Support, R4 Maintainer ([02-roles-permissions](02-roles-permissions.md)).

## 3. V1 / P0 / Baad Mein / Nahin

| Cheez | P0 (demand prototype) | V1 (Phase 1) | Label |
| --- | --- | --- | --- |
| `ispan check` (file, folder, stdin) | Sirf Peppol 3.0.22 UBL Invoice | Support table ke mutabiq | `Approved` |
| Text aur JSON report | Haan | Haan | `Approved` |
| Exit codes 0–5, batch ka sab se bura code | Haan | Haan | `Approved` (ADR-003) |
| Masked values, `--show-values` sirf local terminal | Haan | Haan | `Approved` (ADR-003); terminal/CI ka qaida `Approved` (ADR-005 F-01) |
| English wazahat | Taqreeban 20 fatal rules | Har supported profile ke har fatal rule | `Approved` |
| `ispan rules fetch` aur `rules list` | Haan | Haan, `update` aur `use` ke saath | `Approved` |
| GitHub Actions ki CI misaal | Haan | Haan | `Approved` |
| Version compare (`--compare`) | Nahin | Peppol 3.1.0 ke hal ke baad | `Approved` |
| Support report (redacted) | Nahin | Haan | `Approved` |
| XRechnung, EN16931, CII, Credit Note | Nahin (exit 4) | Engine ke paimane poore hon to | `Approved` |
| Web checker W0: wazahat pages (invoice nahin) | Nahin | P0-06 ke baad; public deploy owner ki alag haan se | `Approved` (owner, 2026-12-17) |
| Web checker W1: browser mein jaanch (invoice save nahin) | Nahin | Sirf shart par ([tajweez](../roadmap/master-roadmap.md#web-checker-ki-tajweez)) | `Candidate` |
| SARIF, German | Nahin | Baad mein | `Approved` |
| Hosted API | Nahin | Nahin; zaroorat par nayi ADR | `Approved` (owner, 2026-12-17, ADR-006) |
| Invoice theek karna, save karna, bhejna, banana | Kabhi nahin | Kabhi nahin | `Approved` |

## 4. Kamyabi Ka Naap

- **P0 (demand test ki shart, sab alag gine jayen):** 3 dohraye gaye asal masle (hafta 1–2), 2 teams bina samjhaye dobara chalayen (hafta 3), 1 team CI pilot (hafta 4), aur ghalat PASS 0 ([product design](00-product-design.md) section 11). Na mile to bara build ruk kar sirf wazahat layer.

### Demand Test Ka Calendar (P0G-12)

| Hafta | Kya | Kaun | P0 se rishta |
| --- | --- | --- | --- |
| 1–2 | 5 teams se baat, 3 teams ke farzi cases | Owner rabta (ijazat owner ki); Claude sawal aur namoona report | P0 ka build isi doran (code ki zaroorat nahin) |
| 2 ke aakhir | Sab se zyada aane wale masle → wazahat wale ~20 rules | Claude | P0-04a ka doosra round (pehla round engine test ke mutation nateejon se, sirf aarzi) |
| 3 | 2 teams naye sample par bina samjhaye | Owner, Claude ki guide | P0-05 ki "source se install" guide aur farzi samples |
| 4 | 1 team CI pilot | Owner | P0-05 ki GitHub Actions misaal |

Tester ko tool: public release nahin; Git tag se source build (`cargo install --git … --tag <P0 tag> invoicespan`) aur README ki guide. `Approved` ([ADR-005](../decisions/ADR-005-p0-owner-faisle.md) F-05, owner 2026-12-14): hafta 1–2 P0 ke build ke saath shuru; 5 German teams se rabta aur calendar ki tareekhein owner ki. Hafta 3 ka pilot OpenPeppol license ki wazahat (F-06) ke baad.
- **V1:** engine ke paimane (section 4) har supported profile par; wazahat coverage report mein ginti ke saath.

## 5. Mafrooze

`einvoice-validator` 0.4.0 Peppol 3.0.22 UBL par Saxon se milta hai (678 official cases aur 3,435 mutants, ghalat PASS 0; [engine test](../reports/engine-test-2026-12-14.md)). Baqi mafrooze aur risks product design section 11 mein.

## 6. Sawal (Phase 1 se pehle)

- Peppol 3.1.0 ka `format-integer()`: upstream [issue #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) post ho chuka (owner, 2026-12-14); jawab ka intezar.
- XRechnung, EN16931, CII aur Credit Note ka engine test.
- OpenPeppol rule files ki license.
- Web checker W1: banayein ya nahin, demand test aur OpenPeppol jawab ke baad owner ([tajweez](../roadmap/master-roadmap.md#web-checker-ki-tajweez)).
