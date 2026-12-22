Document Status: Approved (owner, 2026-12-22; [ADR-008](../decisions/ADR-008-cli-v1.md), aur V1-11 se V1-13 [ADR-010](../decisions/ADR-010-cli-v1-poora.md))

# Phase 1 Roadmap: CLI V1

- **Maqsad:** `ispan` German ERP developer ke asal kaam ka tool bane: Peppol aur XRechnung ki UBL Invoice aur Credit Note, har lazmi rule ki saaf wazahat, aur agle Peppol version ki pehle se tayyari.
- **Shuru ki shart:** demand test ki shart owner ne 2026-12-22 ko Phase 1 shuru karne ke liye hatayi. "Product Baseline v1 — Locked" aur "Architecture Baseline v1 — Locked" owner ne 2026-12-22 ko diye.
- **Kaun:** code aur docs Claude , jaanch Codex (merge ke baad, [ADR-011](../decisions/ADR-011-do-branches.md)).
- **Bunyaad:** [engine test 2](../architecture/validation-evidence.md), [PRD](../prd/01-prd.md), [architecture](../architecture/01-system-architecture.md#v1-phase-1).

## Daaira

| Andar | Baad mein |
| --- | --- |
| Peppol 3.0.22 aur 3.1.0, XRechnung 3.0.2, EN16931 akela (CEN 1.3.16); UBL Invoice aur Credit Note | ZUGFeRD aur Factur-X PDF |
| CII: XRechnung aur EN16931 ([paimane poore](../architecture/validation-evidence.md)) | |
| `--compare`, `--fail-on-next`, support report | |
| `rules update`, `rules use` | crates.io, Homebrew |
| Har fatal rule ki English wazahat | German, SARIF |
| 5 platforms ki binaries banti aur jaanchi jati hain, kahin upload nahin | Public release (Phase 3) |

## Units

Har unit apne tests ke saath, aur har unit par poore Quality Gates aur ab tak ke saare conformance.

**Haalat (2026-12-22):** V1-01 se V1-13 ban gaye aur `development` mein (`0.1.0`). GitHub CI aur paanchon platforms ka build chala (`0.2.2`). Doosri nazar ki jaanch ki kamiyan `0.2.4` mein theek; owner ki aakhri haan baqi.

| Unit | Kya | Pura kab |
| --- | --- | --- |
| V1-01 Engine ka patch | `vendor/` mein do crates; `scripts/check_vendor.py` (crates.io ka hash + hamara patch = `vendor/`); `check_versions.py` (`path` crate ka hash `Cargo.lock` mein nahin rehta, is liye ab yahan se), `deny.toml`, license notice | P0 ka har nateeja wahi; `vendor/` mein koi rules file nahin |
| V1-02 Kai profiles | `profiles.toml` ke naye keys, adapter mein scenario aur `INFO`, D5 profile ke documents se, matn se "3.0.22" nikaalna, JSON schema 1 | P0 ke golden sirf schema 1 ke farq se badlen |
| V1-03 Credit Note | Peppol 3.0.22 Credit Note; maujooda 22 wazahatein Credit Note par bhi durust | 93 official cases; ghalat pass, reject, darja, adhoora 0 |
| V1-04 XRechnung | Fetch (KoSIT), 5 scenarios, ghalat profile par `FAIL` (V1-C) | KoSIT se muqabla: testsuite aur 1,119 official mutants, farq 0; 52 sahi invoices wala ghalat reject test mein |
| V1-05 Peppol 3.1.0 | Fetch, default tareekh se (V1-D), tanbeeh | 711 official cases chale (4 Order chhore); tareekh ke dono taraf test. Baqi tests aur scripts `peppol@3.0.22` poora likhen, warna 2027-02-22 ko khud toot jayenge |
| V1-06 Compare | `--compare`, `--fail-on-next`, text aur JSON | Naya, khatam, warning→fatal, fatal→warning ke farzi cases; exit sirf base version se |
| V1-07 Rules update aur use | `rules update`, `rules use`, chune hue version ki file | Net band, kharab file, beech mein rukna: pichla tayyar pack chalta rahe |
| V1-08a Wazahat: Peppol 3.0.22 | Baqi 398 rules aur BT map; loader kai files ke liye; coverage script har profile par | 420 / 420 |
| V1-08b Wazahat: Peppol 3.1.0 | 149 naye + 16 jin ki shart badli | 548 / 548 |
| V1-08c Wazahat: XRechnung | 66 | 347 / 347. V1-12 mein ek aur mila: `UBL-CR-646`, CEN ki warning jise XRechnung error banata hai; ab 348 / 348 |
| V1-09 Binaries | `release-build.yml`: Linux x64/arm64, macOS Intel/Apple, Windows x64; SHA-256, licenses ki file. Upload nahin: public repo ke Actions artifact har GitHub user utaar sakta hai | Har platform par: `rules fetch`, `check`, `rules use`, rang, masked report. Shaya nahin |
| V1-10 Aakhri jaanch | Privacy test har nayi raah par, README, misaal, docs, report, Codex ki review brief | [Mukammal kab](#mukammal-kab). V1-13 ke baad dobara |
| V1-11 Support report | `--support-report`, text aur JSON; golden, field ki sakht list, invoice ki har value ki talaash, privacy test | Report mein invoice ki koi value nahin; har jagah asal XML mein wahi element dhoonde |
| V1-12 EN16931 akela | KoSIT ki download se sirf CEN ki file; UBL Invoice aur Credit Note; wazahat aur BT map | KoSIT validator se muqabla, sirf CEN ke rules ke saath, farq 0; CEN ke 1,131 UBL unit tests (V1-13 tak ek jaise naam ki wajah se sirf 923 chalte the); 281 / 281 wazahat |
| V1-13 CII | Pehle engine test (XRechnung CII aur EN16931 CII, KoSIT aur Saxon se); phir rules ka chunao file ki qism se, CII ki masking, apni wazahat aur BT map | Paanchon paimane; ghalat PASS, ghalat reject, ghalat darja 0; har fatal rule ki wazahat: 401 / 401 aur 335 / 335. Warna `UNSUPPORTED` aur wajah report mein |

- **Tarteeb:** 01 → 02 → 03, 04, 05 → 06 → 07; 08a 02 ke baad kabhi bhi, 08b 05 ke baad, 08c 04 ke baad; 09 → 10. Phir 11 → 12 → 13, aur 09 aur 10 ki jaanch dobara.
- **V1-A mein doosra raasta chuna jaye to:** V1-01, 05, 06 aur 08b upstream ke release tak rukte hain; baqi units par asar nahin.
- **Wazahat ki jaanch:** ID, stylesheet, BT aur had machine se. Matn: Codex har batch ka kam az kam 10% (aur sab jin mein fix ka element bataya gaya ho) asal rule se milaye; ek bhi ghalat nikle to poora batch dobara.
- **CI wale hisse** (macOS, Windows, GitHub par conformance) push maangte hain. Push owner ki alag haan se; tab tak Linux container ka saboot aur report mein saaf likha hua farq.

## Conformance V1

| Pack | Files | Reference |
| --- | --- | --- |
| Peppol 3.0.22 | Official unit: 581 Invoice, 93 Credit Note | Official tawaqqo |
| Peppol 3.1.0 | Official unit: 617 Invoice, 94 Credit Note | Official tawaqqo |
| XRechnung 3.0.2 | KoSIT testsuite 2026-08-31, Schematron ke apne tests aur official mutants: 1,390 UBL, 804 CII | KoSIT validator 1.6.3 ka faisla aur darja (Java sirf CI mein, user ko nahin) |
| EN16931 1.3.16 | Upar ki sab XRechnung files, CEN ki 15 CII misaalein, aur CEN ke apne unit tests 1.3.16 (1,131 UBL, 9 CII) | Wahi KoSIT validator, KoSIT ki configuration se banaya hua chhota scenario jo sirf CEN ki stylesheet chalata hai; unit tests par CEN ki tawaqqo |

Fail jab: ghalat PASS, ghalat reject, ghalat darja ya be-wajah adhoora 0 se zyada, ya chalne wale cases ki ginti upar se alag. "Rule beech mein ruka" sirf tab jaiz jab reference bhi wahin ruke.

## Tests Aur Break-It

P0 ke [saare tests](phase-00-roadmap.md) aur Break-It qaim. Naye:

| Case | Nateeja |
| --- | --- |
| XRechnung profile, invoice par aam EN16931 ID | `FAIL` 1, "XRechnung 3.0 declare nahin" |
| XRechnung profile, Peppol invoice; ID ghayab; ID khaali | `FAIL` 1 |
| Peppol profile, XRechnung invoice | `FAIL` 1 (Peppol ka apna `R004`) |
| Sirf `INFO` findings | `PASS` 0, findings dikhen |
| Engine ka anjaana flag | Fatal samjha jaye, PASS nahin |
| XRechnung Extension mein `BR-CO-16` | `INFO` (KoSIT jaisa), fatal nahin |
| `--compare` us hi version se, purane version se, ya us profile par jahan doosra version nahin | `BAD_ARGUMENT` 2 |
| `--compare 3.1.0`, 3.1.0 fetch nahin hua | `RULES_MISSING` 5, us version ka command |
| Base PASS, next FAIL | 0; `--fail-on-next` par 1 |
| Base PASS, next adhoora | 0 aur saaf tanbeeh; `--fail-on-next` par 3 |
| Tareekh 2027-02-21 23:59 UTC aur 2027-02-22 00:00 UTC | 3.0.22, phir 3.1.0 |
| `rules use` ki file kharab, anjaana version, ya likhne ki ijazat nahin | 5; `check` chupke se doosra version na chune |
| `rules update` mein ek pack fail | Baqi mukammal, exit 5, purana pack `ready` |
| Do `rules use` ek saath | File kabhi aadhi nahin |
| Credit Note mein naam aur IBAN, compare ki dono reports, notices | Har output masked, file ka naam nahin |

## Mukammal Kab

- Upar ke saare units ban gaye; Quality Gates aur conformance pass; ghalat PASS aur ghalat reject 0.
- Wazahat ki coverage har pack par gini hui, 6 packs, kul 2,333: UBL Peppol 3.0.22 420, 3.1.0 548, XRechnung 348, EN16931 281; CII XRechnung 401, EN16931 335. In mein 28 rules kabhi fail nahin hote ([saboot](../architecture/validation-evidence.md#hudood)).
- Gap-finder ki har finding band ya owner ka faisla.
- Docs, handoff aur report update; Codex ki review brief `Docs/briefs/` mein.
- Test ke folders aur cache volumes saaf, hisab report mein.

## Owner Ka Kaam

| Kya | Kis ko rokta hai |
| --- | --- |
| ADR-008 ke faisle aur dono lock | Ho gaya (2026-12-22) |
| Push ki haan | macOS/Windows aur GitHub CI ka saboot (V1-09, V1-10) |
| Upstream PR ki haan | Kuch nahin; `vendor/` jaldi hatane ke liye |
| Release ki aakhri haan: push, merge, tag, `production`, GitHub Release | Public release (Phase 3); OpenPeppol ka jawab ab nahin rokta (ADR-010 B) |
