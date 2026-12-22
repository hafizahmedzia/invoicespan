Document Status: Locked ("Product Baseline v1 — Locked", owner, 2026-12-22, chat; [ADR-008](../decisions/ADR-008-cli-v1.md)); V1 ka daaira owner ne usi din barhaya ([ADR-010](../decisions/ADR-010-cli-v1-poora.md)). Badalna sirf owner ki haan se. Pichla: P0 (2026-12-14), phases ki tarteeb ([ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md)).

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
| Version compare (`--compare`, `--fail-on-next`) | Nahin | Peppol 3.0.22 bamuqabla 3.1.0 | `Approved` (ADR-008) |
| Peppol 3.1.0 (UBL) | Nahin (exit 4) | Haan, engine ke patch ke saath | `Approved` (ADR-008 V1-A) |
| UBL Credit Note (Peppol, XRechnung) | Nahin (exit 4) | Haan; [paimane poore](../reports/claude-engine-test-v1-2026-12-22.md) | `Approved` (shart poori) |
| XRechnung 3.0.2 UBL | Nahin (exit 4) | Haan; paimane poore | `Approved` (shart poori) |
| Tayyar binaries | Nahin | Banti hain; public release Phase 3 | `Approved` (ADR-008) |
| Support report (redacted) | Nahin | Haan, `--support-report` | `Approved` (owner, 2026-12-22; ADR-010) |
| EN16931 akela (CEN 1.3.16) | Nahin (exit 4) | Haan, UBL Invoice, Credit Note aur CII | `Approved` (owner, 2026-12-22; ADR-010) |
| CII (XRechnung, EN16931) | Nahin (exit 4) | Haan; [paimane poore](../reports/claude-engine-test-cii-2026-12-22.md) | `Approved` (owner, 2026-12-22; ADR-010; shart poori) |
| ZUGFeRD, Factur-X PDF | Nahin | Baad mein | `Deferred` |
| Wazahat pages W0 (invoice nahin) | Nahin | Phase 2, P0-06 ke baad; public deploy owner ki alag haan se | `Approved` (owner, 2026-12-17) |
| Browser checker W1: browser mein jaanch (invoice save nahin) | Nahin | Nahin; Phase 4, sirf jab demand kamyab ho ([roadmap](../roadmap/master-roadmap.md#moakhar-kaam-phase-4-aur-5)) | `Deferred` (owner, 2026-12-17, ADR-007) |
| SARIF, German | Nahin | Baad mein | `Approved` |
| Hosted API | Nahin | Nahin; Phase 5, sirf jab demand barhe | `Deferred` (owner, 2026-12-17, ADR-007) |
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

Tester ko tool: public release nahin; Git tag se source build (`cargo install --git … --tag <P0 tag> invoicespan`) aur README ki guide. `Approved` ([ADR-005](../decisions/ADR-005-p0-owner-faisle.md) F-05, owner 2026-12-14): hafta 1–2 P0 ke build ke saath shuru; 5 German teams se rabta aur calendar ki tareekhein owner ki. Hafta 3 ka pilot OpenPeppol ke jawab (F-06) ka intezar nahin karta (ADR-010 B).
- **V1:** engine ke paimane (product design section 4) har supported profile par, conformance mein har dafa; wazahat ki coverage har profile ke har fatal rule par (UBL: Peppol 3.0.22 420, 3.1.0 548, XRechnung 3.0.2 348, EN16931 281; CII: XRechnung 401, EN16931 335).
- Demand test ki shart Phase 1 ke **shuru** ke liye owner ne 2026-12-22 ko hatayi (chat). Demand ka naap khud jaari hai.

## 5. Mafrooze

`einvoice-validator` 0.4.0 Peppol 3.0.22, XRechnung 3.0.2 aur (patch ke saath) Peppol 3.1.0 ki UBL Invoice aur Credit Note par reference se milta hai: 35,347 files, ghalat PASS 0, ghalat reject 0 ([engine test 2](../reports/claude-engine-test-v1-2026-12-22.md)). XRechnung aur EN16931 ki CII par 17,443 files, wahi nateeja ([CII test](../reports/claude-engine-test-cii-2026-12-22.md)). Baqi mafrooze aur risks product design section 11 mein.

## 6. Khule Sawal

- OpenPeppol rule files ki license: jawab nahin aaya. Owner ne 2026-12-22 ko tay kiya ke release us ka intezar nahin karegi ([ADR-010](../decisions/ADR-010-cli-v1-poora.md) B); rules user khud official jagah se laata hai.
