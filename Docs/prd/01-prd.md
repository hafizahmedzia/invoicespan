Document Status: Ready for owner lock (Product Baseline v1; Claude, 2026-12-17). Khule sawal S-1 se S-3 (section 6); owner ki haan par "Product Baseline v1 — Locked". Pichli haalat: Draft (P0 ki had tak, 2026-12-14); phases [ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md), build [ADR-008](../decisions/ADR-008-phase-1-2-build-demand-gate-ke-baghair.md).

# InvoiceSpan — PRD

Bunyaad: [product design](00-product-design.md) (Approved record, owner, 2026-12-14). Scope, qaidon aur flows ka owner ab yeh PRD (`01`–`05`) hai ([source of truth](../repo-map/01-source-of-truth.md)). Agar yeh kisi Approved product design faisle se takraye to chupke se kisi ek ko na maano: Claude ko batao, owner faisla kare. Kya cheez P0 ka code chalane ki ijazat deti hai: [Docs README](../README.md#kaunsi-file-faisla-karti-hai).

## 1. Masla

German ERP/billing developers ki e-invoice (Peppol, XRechnung) reject hoti hai to validator ka error rule ID aur XPath deta hai, saaf wajah aur fix nahin. Developer ko rule file parh kar andaza lagana parta hai ([product design](00-product-design.md) section 2).

## 2. Log Aur Ilaqa

- **Pehla user:** German ERP/billing developers (`Approved`).
- **Ilaqa:** Germany aur EU; doosre mulk baad mein (`Approved`).
- **Roles:** R1 Developer, R2 CI, R3 Support, R4 Maintainer ([02-roles-permissions](02-roles-permissions.md)).

## 3. V1 / P0 / Baad Mein / Nahin

Phase 1 ka build owner ne demand gate ke baghair manzoor kiya ([ADR-008](../decisions/ADR-008-phase-1-2-build-demand-gate-ke-baghair.md)). Neeche ka V1 column "lean V1" hai: Claude ki 2026-12-17 ki tajweez ([roadmap](../roadmap/master-roadmap.md#cli-v1-ki-tajweez)) jo pehle ke `Approved` V1 se chhota hai. Jahan V1 column pehle se chhota hua, label `Proposed (S-1)` hai: owner ki haan (section 6, sawal S-1) par `Approved`.

| Cheez | P0 (demand prototype) | V1 (Phase 1, lean) | Label |
| --- | --- | --- | --- |
| `ispan check` (file, folder, stdin) | Sirf Peppol 3.0.22 UBL Invoice | Neeche ki support table | `Approved` |
| Text aur JSON report | Haan | Haan (JSON schema v1, [02](../architecture/02-data-model.md#v1-phase-1-ki-tabdeeliyan)) | `Approved` |
| Exit codes 0–5, batch ka sab se bura code | Haan | Haan | `Approved` (ADR-003) |
| Masked values, `--show-values` sirf local terminal | Haan | Haan | `Approved` (ADR-003, ADR-005 F-01) |
| English wazahat | 22 fatal rules | Har supported profile ka har fatal rule (taqreeban 615 alag IDs, neeche) | `Approved` |
| `ispan rules fetch` aur `rules list` | Haan | Haan, har supported profile ke liye | `Approved` |
| `rules update` aur `rules use` | Nahin | Nahin, baad mein (rules ke pins engine se aate hain; naya version naye binary se) | `Proposed (S-1)` |
| GitHub Actions ki CI misaal | Haan | Haan | `Approved` |
| Version compare (`--compare`) | Nahin | Haan, Peppol 3.0.22 bamuqabla 3.1.0 | `Approved`; 3.1.0 ka hissa sawal S-2 par |
| Support report (redacted) | Nahin | Nahin, baad mein | `Proposed (S-1)` |
| Tayyar binaries (Linux, macOS, Windows) | Nahin (source se install) | CI mein bante hain, checksum ke saath; GitHub Release par publish Phase 3 mein owner ki haan se | `Proposed (S-1)` |
| crates.io | Nahin | Nahin, baad mein | `Proposed (S-1)` |
| Wazahat pages W0 (invoice nahin) | Nahin | Phase 2, Phase 1 ke saath ek shot mein; public deploy owner ki alag haan se | `Approved` (owner, 2026-12-17) |
| Browser checker W1 | Nahin | Nahin; Phase 4 ([roadmap](../roadmap/master-roadmap.md#moakhar-kaam-phase-4-aur-5)) | `Deferred` (ADR-007) |
| SARIF, German | Nahin | Baad mein | `Approved` |
| Hosted API | Nahin | Nahin; Phase 5 | `Deferred` (ADR-007) |
| Invoice theek karna, save karna, bhejna, banana | Kabhi nahin | Kabhi nahin | `Approved` |

### V1 Support Table (lean)

Har cell tab V1 mein jab [engine ke paimane](00-product-design.md#engine-ke-paimane) poore hon, report `Docs/reports/` mein; warna `UNSUPPORTED` (exit 4). Engine ki salahiyat Claude ne 2026-12-17 ko `einvoice-validator` ke source (main `5343a8a`, tag `v0.4.0`) se dekhi: XRechnung 3.0.2 (KoSIT configuration 2026-08-31, Schematron 2.6.0) UBL aur CII, aur UBL Credit Note, dono `rules fetch` se maujood hain; Peppol 3.1.0 nahin (`format-integer()`, [issue #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) 2026-12-17 tak khula, koi jawab nahin).

| Profile | UBL Invoice | UBL Credit Note | CII | Label |
| --- | --- | --- | --- | --- |
| Peppol 3.0.22 | V1 (P0 mein paimane poore) | V1 shart | Nahin | `Approved` |
| Peppol 3.1.0 (lazmi 2027-02-22) | V1, engine ka hal sawal S-2 par; tab tak `UNSUPPORTED` | Wahi | Nahin | `Approved` (scope); raasta S-2 |
| XRechnung 3.0.2 (kam az kam 2027-07-31 tak) | V1 shart | V1 shart | Baad mein (`UNSUPPORTED`) | `Proposed (S-1)` |
| EN16931 akela (CEN 1.3.17) | Baad mein | Baad mein | Baad mein | `Proposed (S-1)` |
| ZUGFeRD / Factur-X (PDF samet) | Baad mein | — | Baad mein | `Approved` (baad mein) |

- **Default version:** `peppol` (bina `@`) us din lazmi version hai: `profiles.toml` mein sab se naya version jis ki `mandatory_from` aaj (UTC) ya pehle ho. 2027-02-22 se `peppol` = 3.1.0, agar woh supported ho; warna 3.0.22 aur report mein saaf tanbeeh. Report hamesha asal version dikhati hai (BR-08). `Andaza` (Claude, product design ka "Version Compare Ka Qaida"), lock S-1 ke saath.
- **Wazahat ki ginti (Claude ne 2026-12-17 ko official files se gini, regex se, `Andaza`):** Peppol 3.0.22 mein 420 alag fatal IDs (CEN 1.3.16 + Peppol), 3.1.0 mein 548 (149 naye, 21 khatam, 6 warning se fatal, 10 ka matn badla), XRechnung 3.0.2 ke apne 46 fatal IDs (CEN ke rules KoSIT ki compile mein). Sab mila kar taqreeban 615 alag IDs. Har profile-version ki file alag; ek ID ka matn profiles mein ek jaisa rakha ja sakta hai.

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
- **V1:** engine ke paimane (product design section 4) har supported profile aur document type par, har ek ki report `Docs/reports/` mein; har supported profile ke fatal rules ki 100% wazahat, `coverage` job ki ginti se; ghalat PASS 0.
- **Demand test (ADR-008 ke baad):** ab Phase 1 ke build ki shart nahin; Release (Phase 3) aur scope ke agle faisle ke liye owner dekhenge.

## 5. Mafrooze

`einvoice-validator` 0.4.0 Peppol 3.0.22 UBL par Saxon se milta hai (678 official cases aur 3,435 mutants, ghalat PASS 0; [engine test](../reports/engine-test-2026-12-14.md)). Baqi mafrooze aur risks product design section 11 mein.

## 6. Sawal (Phase 1 ke lock se pehle, owner)

Yeh sawal "Product Baseline v1 — Locked" se pehle. Jin units par in ka asar nahin, woh in ke baghair tayyar hain ([phase-01](../roadmap/phase-01-roadmap.md)).

- **S-1 Lean V1 ka scope:** upar ki table jaisa? Andar: Peppol 3.0.22 aur 3.1.0 (Invoice aur Credit Note), compare, XRechnung 3.0.2 UBL (Invoice aur Credit Note), har fatal rule ki wazahat, CI mein bani binaries. Baad mein: CII (XRechnung CII samet), ZUGFeRD/Factur-X, EN16931 akela, support report, `rules update`/`use`, crates.io, SARIF, German. Claude ki tajweez: haan. Wajah: German developers ka asal kaam Peppol aur XRechnung UBL hai, aur 3.1.0 2027-02-22 se lazmi hai; baqi cheezein jawab aane ke baad.
- **S-2 Peppol 3.1.0 ka raasta:** upstream [issue #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) (2026-12-14) par 2026-12-17 tak koi jawab nahin. (a) Intezar; (b) hamara patch: `einvoice-validator` ka fork aap ke GitHub par, `format-integer()` ki chhoti support (sirf decimal pictures jaise `'00'`), Cargo `[patch.crates-io]` se (nayi dependency source, D-03), aur chaho to upstream ko PR (public post, aap ki haan); (c) V1 mein 3.1.0 `UNSUPPORTED` hi rahe. Claude ki tajweez: 2027-01-09 tak (a), phir (b). Wajah: 3.1.0 ke baghair compare ka asal faida nahin, aur 22 Feb ke baad 3.0.22 purana. Claude ke test mein ek expression badal kar 4,150 cases par Saxon se farq zero tha ([engine test](../reports/engine-test-2026-12-14.md)), is liye patch chhota hai.
- **S-3 W0 ki dependency:** `web/` ke liye sirf npm package `astro` (aur us ki apni dependencies), Node LTS. Owner ne Astro 2026-12-14 ko chuna tha; D-03 ke mutabiq yeh nayi dependency ki manzoori hai. Koi aur npm package nahin; TOML se JSON Python ki standard library (`tomllib`) se.
- **Pehle se khule:** OpenPeppol rule files ki license (release aur pilot se pehle, ADR-005 F-06); demand test ke jawab (Phase 3 ka faisla).
