Document Status: Draft (P0 ki had tak, 2026-12-14). Phase 1 se pehle poora PRD aur "Product Baseline v1 — Locked" ([ADR-004](../decisions/ADR-004-p0-prototype.md)).

# InvoiceSpan — PRD

Asal sach: [product design](00-product-design.md) (Approved, owner, 2026-12-14). Yeh file us ka khulasa aur P0 ka scope hai; farq ho to product design ke faisle maane jayen aur yeh file theek ho.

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
| Masked values, `--show-values` sirf local | Haan | Haan | `Approved` (ADR-003) |
| English wazahat | Taqreeban 20 fatal rules | Har supported profile ke har fatal rule | `Approved` |
| `ispan rules fetch` aur `rules list` | Haan | Haan, `update` aur `use` ke saath | `Approved` |
| GitHub Actions ki CI misaal | Haan | Haan | `Approved` |
| Version compare (`--compare`) | Nahin | Peppol 3.1.0 ke hal ke baad | `Approved` |
| Support report (redacted) | Nahin | Haan | `Approved` |
| XRechnung, EN16931, CII, Credit Note | Nahin (exit 4) | Engine ke paimane poore hon to | `Approved` |
| Web checker, hosted API, SARIF, German | Nahin | Baad mein | `Approved` |
| Invoice theek karna, save karna, bhejna, banana | Kabhi nahin | Kabhi nahin | `Approved` |

## 4. Kamyabi Ka Naap

- **P0:** 30 din ke demand test ke hafta 3–4 mein 2 teams bina samjhaye chalayein aur 1 team CI mein pilot kare; koi ghalat PASS nahin ([product design](00-product-design.md) section 11).
- **V1:** engine ke paimane (section 4) har supported profile par; wazahat coverage report mein ginti ke saath.

## 5. Mafrooze

`einvoice-validator` 0.4.0 Peppol 3.0.22 UBL par Saxon se milta hai (678 official cases aur 3,435 mutants, ghalat PASS 0; [engine test](../reports/engine-test-2026-12-14.md)). Baqi mafrooze aur risks product design section 11 mein.

## 6. Sawal (Phase 1 se pehle)

- 🆕 P0 ke technical faisle D-01 se D-08 ([ADR-004](../decisions/ADR-004-p0-prototype.md)): owner ki ek haan.
- Peppol 3.1.0 ka `format-integer()` (upstream issue owner ki ijazat se).
- XRechnung, EN16931, CII aur Credit Note ka engine test.
- OpenPeppol rule files ki license.
