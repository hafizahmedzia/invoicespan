Document Status: Approved (owner: "Product Design Approved", 2026-12-14). Ab sirf record; aage ka sach PRD `01`–`05`.

# InvoiceSpan — Product Design

Labels: `Pakka` (official ya primary source khud khola, ya owner ka faisla), `Andaza` (ek source ya hamara nateeja), `Owner se tasdeeq`, `Pending`. Kisi project ka apna test daawa "project ka daawa" hai; hum ne use chala kar nahin dekha.

## 1. Idea Aur Hamari Samajh

Owner (2026-12-14): open-source toolkit jo e-invoices check kare aur errors saaf zaban mein samjhaye. Poora project abhi design, build phases mein. Phase 1: Rust core library, `ispan` CLI, rules pack (Peppol BIS 3.0, XRechnung, EN16931). Baad mein: web checker (Astro, Cloudflare Pages) aur hosted API (owner ka server). Sab open source; kamai hosted version aur support se.

Samajh (5 lines):

1. EU mein e-invoice bhejne wale developers ko validator ke errors (rule ID, XPath, Schematron text) samajh nahin aate.
2. Rust mein tez validators 2026 mein aa chuke hain; tezi ab farq nahin, samjhana farq hai.
3. InvoiceSpan maujooda official rules par chalega aur har error ko field, wajah aur agle qadam mein badlega.
4. Rules har chhe mahine badalte hain; "naye rules mein meri invoice ka kya hoga" bhi InvoiceSpan batayega.
5. Pehle 30 din mein demand naapi jayegi, phir bara build.

## 2. Masla Aur Aaj Ka Tareeqa

- Teams KoSIT Validator (Java), phive (Java library), Mustang (Java) ya online validators chalati hain. `Andaza` (Codex aur Gemini dono).
- Errors raw rule text aur XPath mein aate hain; KoSIT mein German message ki maang ([issue #108](https://github.com/itplr-kosit/validator-configuration-xrechnung/issues/108)) aur Mustang mein German/French messages ki maang ([#1344](https://github.com/ZUGFeRD/mustangproject/issues/1344)). `Andaza` (Codex ne khola; Claude ne nahin).
- Rule version badalne se wahi file pass se fail ho jati hai ([Mustang #1027](https://github.com/ZUGFeRD/mustangproject/issues/1027)). `Andaza` (Codex).
- KoSIT par rule crash ke bawajood "valid" dikhne ka case ([#214](https://github.com/itplr-kosit/validator/issues/214)): "jaanch adhoori" ko pass na samjhna. `Andaza` (Codex aur Gemini dono).
- Online validators par asal invoices upload karna privacy ki wajah se mushkil. `Andaza` (Gemini).

## 3. Log Aur Ilaqa

### Germany Ki Tareekhein

| Tareekh | Kya | Label, source |
| --- | --- | --- |
| 2025-01-01 | Domestic B2B mein structured e-invoice receive karna lazmi | `Andaza` (Codex aur Gemini dono; [BMF FAQ](https://www.bundesfinanzministerium.de/Content/DE/FAQ/e-rechnung.html)) |
| 2026-12-31 tak | Sab ke liye transition: paper, ya buyer ki razamandi se doosra electronic format | `Pakka`, [§27(38) Nr. 1 UStG](https://www.gesetze-im-internet.de/ustg_1980/__27.html) |
| 2027-01-01 | Pichhle saal €800,000 se zyada turnover wale: e-invoice bhejna lazmi | `Pakka`, §27(38) Nr. 2 UStG |
| 2027-12-31 tak | €800,000 ya kam turnover, aur EDI (buyer ki razamandi): transition | `Pakka`, §27(38) Nr. 2–3 UStG |
| 2028-01-01 | Sab domestic B2B par structured e-invoice | `Pakka` (§27(38) ke baad koi transition nahin) |

### EU

- ViDA (Directive 2025/516): 2030-07-01 se intra-EU cross-border B2B structured e-invoice aur digital reporting. `Andaza` (dono reports, [EUR-Lex](https://eur-lex.europa.eu/eli/dir/2025/516/oj/eng)).
- Belgium, France, Poland ki 2026–2027 tareekhein: Gemini ke secondary sources. `Pending`.

### Log

| Group | Kyun | Label |
| --- | --- | --- |
| German ERP, billing aur integration developers | Export ke errors aur rules update; CLI aur CI unka tool | Pehla user: `Pakka` (owner, 2026-12-14) |
| ERP / accounting software vendors aur support | Har rule update par regression test; customer ko wajah samjhana | `Andaza` |
| DevOps / CI | Bina Java chhota tool, exit codes, JSON | `Andaza` (Gemini) |
| Accountants | CLI nahin chalate; web checker ke user (baad ka phase) | `Andaza` |

## 4. Field Ki Apps

### Teenon Reports Ka Muqabla

- **Sab mutafiq:** Rust mein teen validators maujood hain; raw error text masla hai; Peppol ki apni rule files ka license wazeh nahin; Germany ki tareekhein upar wali.
- **Farq 1 (Peppol 3.1.0 ki tareekh):** Codex: publish 23 Nov 2026, lazmi 22 Feb 2027. Gemini: 2 Dec 2026 aur 24 Feb 2027. Official schedule Codex ki tareekhein dikhata hai. `Pakka`, [release notes](https://docs.peppol.eu/poacc/billing/3.0/2026-Q4/release-notes/), [OpenPeppol schedule](https://peppol.org/documentation/technical-documentation/post-award-documentation/).
- **Farq 2 (Promaris ka test):** README mein do test hain: 255 incoming invoices (KoSIT 1.6.1) aur 8,357 outgoing XRechnung invoices, sab CII (KoSIT 1.6.3). Gemini ka 8,357 sahi tha. `Pakka` (README, Claude aur Codex, 2026-12-14).
- **Farq 3 (hupe1980 ke rules):** README ab 338 rules kehta hai; Gemini sahi tha. `Pakka`.
- **Sirf Codex:** InvoiceLint jaisi paid services jo wazahat bechti hain. `Andaza`.

### Rust Validators

| Project | Kya karta hai | Kami | Label |
| --- | --- | --- | --- |
| [einvoice-validator](https://github.com/einvoice-validator/einvoice-validator) 0.4.0 (2026-11-10) | Apna pure-Rust XSLT/XPath engine jo official files chalata hai; Peppol 3.0.22, XRechnung 3.0.2 (Schematron 2.6.0), CEN 1.3.17; Peppol aur XRechnung files `rules fetch` se download aur hash check; JSON/SVRL; exit codes 0–3 | Wazahat aur fix hint nahin; Peppol 3.1.0 load nahin hota (hamara test); ek hi maintainer; 0.x | `Pakka`; package license `MIT AND EUPL-1.2 AND` OASIS, UN/CEFACT aur W3C notices (crates.io) |
| [Promaris xrechnung-zugferd-validator](https://github.com/Promaris-Service/xrechnung-zugferd-validator) | Original KoSIT aur Mustang files `oxixml` par; XRechnung, ZUGFeRD, Factur-X; WASI | Peppol nahin; wazahat nahin; ek maintainer, 5 commits (Oct 2026) | `Pakka`; MIT OR Apache-2.0 |
| [hupe1980/en16931](https://github.com/hupe1980/en16931) 0.13.0 | 338 rules Rust mein dobara likhe; Peppol 3.1.0 support (0.12.0 se); `explain` aur `diff` (do invoices) | 77 mulki rules nahin bane, un mein 60 fatal; official Schematron nahin chalata, is liye ghalat PASS aur drift ka khatra | `Pakka`, [profiles](https://github.com/hupe1980/en16931/blob/v0.13.0/site/content/docs/profiles.md) |

### InvoiceSpan Ki Jagah (Wedge)

Koi tool yeh teen kaam ek saath nahin karta: (1) official rules par saaf zaban ki wazahat aur fix ka ishara, (2) rules version badalne ka asar ("aaj ki warning February mein kis field par invoice rokegi"), (3) adhoori jaanch ko pass se alag dikhana. `Andaza` (teenon reports).

### Engine Ka Faisla

`Pakka` (owner, 2026-12-14), [ADR-002](../decisions/ADR-002-engine-slot.md) aur [ADR-003](../decisions/ADR-003-v1-hadein.md):

1. Core mein engine slot: `ispan` ki command aur report wahi rahe, andar engine badal sake.
2. V1 mein `einvoice-validator`: ek chhota binary, Java nahin.
3. KoSIT, phive aur Saxon (Java) sirf CI aur testing mein reference; user ko kabhi ship nahin.
4. Jo profile engine ke paimane poore na kare, woh `UNSUPPORTED` (exit code 4); invoice kisi hosted service ko khud-ba-khud nahin jati. (ADR-002 ka Java fallback isi se badla; default, owner badal sakte hain.)
5. Apna engine tab, jab asal test dikhaye ke maujooda engine rukawat hai.

### Engine Test (2026-12-14)

`Pakka`, poori report: [engine test](../reports/engine-test-2026-12-14.md).

- **Peppol 3.0.22 (UBL):** 678 official unit cases aur 3,435 mutation files par Saxon-HE jaisa nateeja; ghalat PASS 0, ghalat reject 0.
- **Peppol 3.1.0:** bina tabdeeli load nahin hota (`format-integer()` function nahin). Ek line badal kar 4,150 cases mein farq zero. Upstream fix ya hamara patch aane tak `UNSUPPORTED`; 22 Feb 2027 se pehle hal zaroori.
- **Tezi:** ek invoice 0.115 s aur 34 MB; Saxon 3.18 s aur 208 MB.
- **XRechnung 3.0.2, EN16931 akela, CII, Credit Note:** `Pending` (KoSIT ki site test machine se band thi).

### Engine Ke Paimane

Koi profile/format tab V1 mein jata hai jab yeh sab poore hon (Codex gap-finder GF-02):

1. Official test suites par ghalat PASS zero.
2. Reference ke muqable mein koi be-wajah ghalat reject nahin.
3. Tamam lazmi tests mukammal chalein; chhore hue tests ki ginti alag darj ho.
4. Rule ID aur shiddat (fatal/warning) reference se milein.
5. Test ki tareekh, engine version, rules hash aur report `Docs/reports/` mein.

### Support Table (V1)

"V1 shart" = paimane poore hon to V1, warna `UNSUPPORTED`.

| Profile | UBL Invoice | UBL Credit Note | CII |
| --- | --- | --- | --- |
| Peppol 3.0.22 | V1 (paimane poore) | V1 shart (test Pending) | Nahin (Peppol network UBL chalata hai, `Andaza`) |
| Peppol 3.1.0 | `UNSUPPORTED` jab tak engine load na kare | `UNSUPPORTED` | Nahin |
| XRechnung 3.0.2 | V1 shart | V1 shart | V1 shart |
| EN16931 (CEN 1.3.17) | V1 shart | V1 shart | V1 shart |

### Rules Aur License

Har cheez apni license par ([ADR-003](../decisions/ADR-003-v1-hadein.md)):

| Cheez | License | Label |
| --- | --- | --- |
| InvoiceSpan ka code aur apni wazahatein | Apache-2.0 | `Pakka` (ADR-001) |
| `einvoice-validator` 0.4.0 package | `MIT AND EUPL-1.2 AND LicenseRef-OASIS-Copyright-Notice AND LicenseRef-UN-CEFACT-Copyright-Notice AND W3C-19980720` | `Pakka` (crates.io, Cargo.toml) |
| CEN EN 16931 artifacts 1.3.17 | EUPL-1.2 (v1.2.3 tak Apache-2.0) | `Pakka`, [ConnectingEurope](https://github.com/ConnectingEurope/eInvoicing-EN16931) |
| KoSIT XRechnung configuration | Apache-2.0 | `Andaza` (Codex aur Gemini) |
| OpenPeppol rule files | Repo mein LICENSE nahin; redistribution `Pending` (OpenPeppol se tahreeri wazahat) | `Pakka` (repo khola) |

- Bahar ka koi rules pack public binary mein shamil karna `Pending`; tab tak user ki machine par official source se download aur hash check.
- XRechnung 3.0 kam az kam 2027-07-31 tak; 4.0 final Spring 2027. `Pakka`, [xeinkauf.de](https://xeinkauf.de/xrechnung/versionen-und-bundles/).
- Peppol 3.0.22 (hotfix) 2026-12-14 se lazmi; 3.1.0 mein 6 rules warning se fatal: `DE-R-T02`, `PEPPOL-COMMON-R054`, `R055`, `R056-1`, `R056-2`, `R057`. `Pakka`, release notes aur schedule.

## 5. Roles

V1 mein login ya accounts nahin; roles istemal ke tareeqe hain.

| Role | Kaun | Kya karta hai | Label |
| --- | --- | --- | --- |
| R1 Developer | German ERP/billing developer | Apni machine par invoice check, error samajhna, export theek karna | `Pakka` (owner) |
| R2 CI | Developer ki pipeline | Har build par sample invoices check; fail par build rokna | `Andaza` |
| R3 Support | Vendor ki support team | Developer ki redacted report parh kar customer ko wajah batana | `Andaza` |
| R4 Maintainer | InvoiceSpan ki team (Codex code, Claude wazahat, owner release) | Naya rules version jaanchna, wazahat likhna, release | `Andaza` |

## 6. Safar

Command ke naam tajweez hain; pakke naam Stage 7 (`architect`).

1. **J1 Rejected invoice (R1):** invoice reject hui → `ispan check invoice.xml --profile peppol` → har ghalti par field (BT number), wajah aur fix ka ishara → export theek → dobara chala kar PASS.
2. **J2 Naya rules version (R1):** `ispan check invoice.xml --profile peppol --compare 3.1.0` → "aaj warning, 22 Feb 2027 se fatal" wali list field ke saath → fix ki planning.
3. **J3 CI (R2):** pipeline `ispan check samples/ --format json` chalati hai → fatal par exit code 1, adhoori jaanch par bhi build fail → JSON report artifact.
4. **J4 Pehli dafa (R1):** install → `ispan rules fetch` → rules official source se download aur hash check → offline bhi chalta hai.
5. **J5 Support (R3):** developer report bhejta hai → report mein engine, profile, rules version aur hash → wahi nateeja dobara banaya ja sakta hai.
6. **J6 Install, update, wapsi (R1):** GitHub Releases ka binary ya `cargo install invoicespan` (naam 2026-12-14 ko khaali tha, Gemini; Homebrew baad mein) → `ispan rules update` → update fail ho to pichla fetch shuda pack chalta rahe, saaf tanbeeh ke saath → `ispan rules use <version>` se purane pack par wapsi. Purane pack par offline check par report mein tanbeeh: "naya lazmi version maujood hai".
7. **J7 Privacy ke saath support (R1, R3):** developer `ispan check --support-report` chalata hai → report mein rule IDs, BT fields, XPath jagah, engine aur rules hash, lekin values masked aur invoice ka matn nahin → support apni test invoice par wahi rules version chala kar masla dobara banata hai.
8. **J8 Naya rules version (R4):** OpenPeppol ya KoSIT naya version → rules pack metadata (URL, hash, lazmi tareekh) update → CI mein reference ke saath official tests → paimane poore to naye rules ki wazahat aur release; na hon to woh version `UNSUPPORTED`.

## 7. Agar Aisa Ho To

- **Engine koi rule nahin chala saka:** "jaanch adhoori", PASS kabhi nahin (exit 3).
- **Profile ya version supported nahin:** `UNSUPPORTED` (exit 4); kisi doosri service ko invoice nahin jati.
- **Rules download nahin hue / hash na mila:** check nahin chalega; saaf message aur fetch ka command (exit 5).
- **Offline:** pehle se fetch shuda rules se chale; report mein rules ki tareekh aur purane version ki tanbeeh.
- **Unknown rule ID (wazahat nahin likhi):** asal rule text, official link aur "wazahat abhi nahin"; andaze ka fix nahin.
- **Ghalat profile:** XRechnung invoice par sirf CEN check ho to bhi "XRechnung PASS" nahin; profile hamesha saaf.
- **File XML nahin ya kharab:** kaunsi line par masla (exit 2).

### Exit Codes

`Pakka` (default, [ADR-003](../decisions/ADR-003-v1-hadein.md); owner badal sakte hain).

| Haalat | Code |
| --- | --- |
| Sab checks kamyab, ya sirf warnings | 0 |
| Invoice validation fail | 1 |
| Kharab XML ya input; khaali folder | 2 |
| Engine failure ya adhoori jaanch | 3 |
| Unsupported profile ya version | 4 |
| Rules download ya configuration failure | 5 |

Batch: sab se bura code, is tarteeb se: 5 > 4 > 3 > 2 > 1 > 0. Misaal: 90 pass, 7 fail, 3 adhoori → 3. Har file ka alag nateeja aur aakhir mein ginti.

### Version Compare Ka Qaida

`Andaza` (Claude), command ke naam Stage 7.

- Default: "abhi lazmi" version bamuqabla "agla shaya shuda" version, schedule ki tareekhon se (rules pack metadata). Lazmi tareekh guzarne par default khud agla version.
- Report: dono ka alag verdict; naye errors, khatam errors, warning se fatal aur fatal se warning.
- Exit code: sirf "abhi lazmi" version ke verdict se; agle version ki tabdeeliyan tanbeeh. `--fail-on-next` jaisa option CI ko agle version par bhi rok sake.
- Ek version adhoora ya unsupported ho to us ka verdict wahi dikhe; exit code par asar upar wale qaide se.
- Peppol 3.1.0 abhi `UNSUPPORTED` hai, is liye compare ki pehli misaal us ke hal par munhasir hai.

### Data Ki Hifazat

`Pakka` (owner: invoices kabhi save nahin; tafseel default, [ADR-003](../decisions/ADR-003-v1-hadein.md)).

- Terminal, text aur JSON report (CI artifact samet): naam, pata, VAT ID, IBAN aur account numbers default masked. Values sirf user ki apni marzi se aur sirf local (`--show-values` jaisa option).
- Invoice ki koi temp copy disk par nahin; stdin se bhi parh sake.
- Logs aur crash reports mein invoice ka matn ya values nahin; sirf file ka naam, rule ID aur error.
- Support report (J7) hamesha redacted.
- Web checker aur hosted API (baad mein) par bhi yahi, aur koi storage nahin.
- Release se pehle privacy test: jaanch ke baad logs aur temp jagah mein invoice data na mile.

## 8. V1 / Baad Mein / Nahin

`Pakka` (owner ke jawab 2026-12-14) aur `Andaza` (Claude ki taqseem):

- **V1:** `ispan check` section 4 ki support table ke mutabiq; English wazahat (section 10 ki coverage); version compare (Peppol 3.1.0 ke hal ke baad); adhoori jaanch alag; text aur JSON output; exit codes 0–5; masked report; rules fetch, hash aur wapsi; report mein engine, profile aur rules version.
- **Baad mein:** German wazahat (owner: "thori der baad"); SARIF; web checker; hosted API; XRechnung 4.0; ZUGFeRD/Factur-X PDF; doosre mulk, Pakistan FBR samait (owner: baad mein).
- **Nahin:** invoice khud theek karna (owner: sirf ishara); invoices save karna (owner: kabhi nahin); invoice bhejna (Peppol access point nahin); invoice banana; tax ka mashwara.

## 9. Screens Ki Kachi List

CLI ke "screens": (1) `check` ki text report, (2) JSON report, (3) version compare report, (4) support report (redacted), (5) `rules` list, update aur wapsi, (6) help aur errors. Web checker ki screens baad ke phase mein.

## 10. Kamyabi Ka Naap

- **Demand:** 30 din ke test ki shartein (section 11). `Pakka` (owner: pehle test).
- **Durusti:** section 4 ke engine ke paimane, har supported profile aur format par. `Pakka` (default).
- **Kharcha:** sirf muft services aur owner ka server. `Pakka` (owner).

### Wazahat Ki Coverage (V1)

`Andaza` (Claude), ginti rules pack se Stage 7 mein.

- Har supported profile ke har **fatal** rule ki apni English wazahat: field (BT), wajah, fix ka ishara.
- Warnings aur baqi rules: asal rule text, official link aur "wazahat abhi nahin"; banaya hua fix kabhi nahin.
- Report mein ginti: kitni findings ki apni wazahat thi.
- Zimmedar: wazahat ka matn Claude likhe, Codex rules pack mein jore, har naye rules version par dono (J8).

## 11. Mafrooze Aur Risks

Risk darja: Medium (owner, 2026-12-14), kyunke hosted version mein karobari data aayega.

1. **Demand:** teams `ispan` chalayengi. `Pending`.
2. **Engine:** `einvoice-validator` Peppol 3.1.0 chalayega. `Pending` (3.0.22 par paimane poore; 3.1.0 ko ek function chahiye, upstream issue owner ki ijazat se).
3. **Ek maintainer:** `einvoice-validator` ka ek hi insani contributor; slot aur MIT fork se bachao. `Pakka` (contributors).
4. **License:** Peppol rules download kar ke chalana jaiz hai. `Pending` (OpenPeppol).
5. **Wazahat:** saaf zaban ki wazahat ghalat fix nahin sujhayegi. `Pending` (test).
6. **Waqt:** har chhe mahine rules update ke liye maintainer ka waqt. `Owner se tasdeeq`.

### 30 Din Ka Demand Test (Codex ki tajweez, owner manzoor)

Hafta 1–2 bina code (baat cheet aur haath se banayi namoona report); hafta 3–4 ke liye chhota prototype chahiye.

- **Hafta 1:** 5 German billing/ERP teams se baat: aakhri rejection, aaj ka validator, waqt kitna laga.
- **Hafta 2:** 3 teams ke banaye hue (asal data ke baghair) cases par unka validator aur hamari report ki namoona wazahat.
- **Hafta 3:** 2 teams naye sample par bina samjhaye dobara chalayein.
- **Hafta 4:** kam az kam 1 team apni CI mein pilot chalaye.
- **Aage barhne ki shart:** 3 dohraye gaye asal masle, 2 dobara istemal karne wale, 1 CI trial, koi ghalat pass nahin. Na mile to bara build rok kar sirf wazahat layer.
- Logon se rabta owner ki ijazat se.

### Demand Prototype (P0)

`Pakka` (owner ne P0 manzoor kiya, 2026-12-14; [ADR-004](../decisions/ADR-004-p0-prototype.md)). Prototype ki manzoori aur Phase 1 ki manzoori alag. Yeh Console lifecycle (PRD, architecture, roadmap) se pehle code hai, is liye owner ki alag ijazat.

- **Scope:** `ispan check` sirf Peppol 3.0.22 UBL Invoice; text aur JSON report; exit codes 0–5; masked values; hafta 1–2 mein sab se zyada aane wale taqreeban 20 fatal rules ki wazahat; ek CI misaal (GitHub Actions).
- **Nahin:** compare, XRechnung, CII, web, hosted API.
- **Zimmedar:** Codex code; Claude brief aur wazahat ka matn; owner manzoori.
- **Waqt:** taqreeban 1 hafta. `Andaza`.

## 12. Idea Ke Nukte → Kahan

Wazahat: 4, 6, 10. Peppol, XRechnung, EN16931: 4, 8. Core, CLI, rules pack: 4, 6, 8. Web checker aur hosted API: 8 (baad mein). Open source aur kamai: 4 (license), 13.

## 13. Owner Ke Sawal

Sab manzoor (owner, 2026-12-14). `Pakka`.

1. **Pehla user:** German ERP aur billing developers. Manzoor.
2. **Wazahat ki zaban:** V1 English, German thori der baad. Manzoor.
3. **Fix:** fix ka ishara; khud theek nahin. Manzoor.
4. **Invoice data:** web aur hosted version invoices kabhi save nahin karenge. Manzoor.
5. **Phase 1 kab tak:** pehle 30 din ka demand test, phir faisla. Manzoor.
6. **Mahana kharcha:** sirf muft services aur apna server. Manzoor.
7. **Contributions:** issues shuru se, code ke PRs Phase 1 ke baad. Manzoor.
8. **Risk darja:** Medium. Manzoor.
9. **Doosre mulk (Pakistan FBR waghera):** baad mein. Manzoor.
10. **Engine:** slot, V1 mein `einvoice-validator`, Java sirf testing, apna engine baad mein. Manzoor ([ADR-002](../decisions/ADR-002-engine-slot.md)). Fallback ki jagah `UNSUPPORTED` default hai ([ADR-003](../decisions/ADR-003-v1-hadein.md)); owner badal sakte hain.

## 14. Sources

Sab 2026-12-14 ko dekhe gaye.

- [Peppol BIS 3.1.0 release notes](https://docs.peppol.eu/poacc/billing/3.0/2026-Q4/release-notes/)
- [OpenPeppol post-award schedule](https://peppol.org/documentation/technical-documentation/post-award-documentation/)
- [OpenPeppol peppol-bis-invoice-3](https://github.com/OpenPeppol/peppol-bis-invoice-3)
- [§27 UStG](https://www.gesetze-im-internet.de/ustg_1980/__27.html)
- [XRechnung Versionen und Bundles](https://xeinkauf.de/xrechnung/versionen-und-bundles/)
- [ConnectingEurope eInvoicing-EN16931](https://github.com/ConnectingEurope/eInvoicing-EN16931)
- [einvoice-validator](https://github.com/einvoice-validator/einvoice-validator)
- [Promaris xrechnung-zugferd-validator](https://github.com/Promaris-Service/xrechnung-zugferd-validator)
- [hupe1980/en16931](https://github.com/hupe1980/en16931)
- [phive-rules](https://github.com/phax/phive-rules), [KoSIT validator](https://github.com/itplr-kosit/validator)
- [einvoice-validator 0.4.0 on crates.io](https://crates.io/crates/einvoice-validator)
- [Engine test](../reports/engine-test-2026-12-14.md)
- Codex, Gemini aur Claude ki research reports, Codex ki engine report aur gap-finder report (2026-12-14), repo se bahar; un ke baqi sources wahin.
