Document Status: Draft. Research aur owner ke 10 jawab shamil (Claude, 2026-12-14); "Product Design Approved" se pehle Codex `gap-finder quick`.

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
| [einvoice-validator](https://github.com/einvoice-validator/einvoice-validator) 0.4.0 (2026-11-10) | Apna pure-Rust XSLT/XPath engine jo official files chalata hai; Peppol 3.0.22, XRechnung 3.0.2 (Schematron 2.6.0), CEN 1.3.17; Peppol aur XRechnung files `rules fetch` se download aur hash check; JSON/SVRL; exit codes 0–3 | Wazahat aur fix hint nahin; Peppol 3.1.0 ka pin nahin; ek hi maintainer; 0.x | `Pakka`; Saxon-HE se mel (Peppol 707 cases, XRechnung 3,198) project ka daawa |
| [Promaris xrechnung-zugferd-validator](https://github.com/Promaris-Service/xrechnung-zugferd-validator) | Original KoSIT aur Mustang files `oxixml` par; XRechnung, ZUGFeRD, Factur-X; WASI | Peppol nahin; wazahat nahin; ek maintainer, 5 commits (Oct 2026) | `Pakka`; MIT OR Apache-2.0 |
| [hupe1980/en16931](https://github.com/hupe1980/en16931) 0.13.0 | 338 rules Rust mein dobara likhe; Peppol 3.1.0 support (0.12.0 se); `explain` aur `diff` (do invoices) | 77 mulki rules nahin bane, un mein 60 fatal; official Schematron nahin chalata, is liye ghalat PASS aur drift ka khatra | `Pakka`, [profiles](https://github.com/hupe1980/en16931/blob/v0.13.0/site/content/docs/profiles.md) |

### InvoiceSpan Ki Jagah (Wedge)

Koi tool yeh teen kaam ek saath nahin karta: (1) official rules par saaf zaban ki wazahat aur fix ka ishara, (2) rules version badalne ka asar ("aaj ki warning February mein kis field par invoice rokegi"), (3) adhoori jaanch ko pass se alag dikhana. `Andaza` (teenon reports).

### Engine Ka Faisla

`Pakka` (owner, 2026-12-14), tafseel [ADR-002](../decisions/ADR-002-engine-slot.md):

1. Core mein engine slot: `ispan` ki command aur report wahi rahe, andar engine badal sake.
2. V1 mein `einvoice-validator`: ek chhota binary, Java nahin.
3. KoSIT aur phive (Java) sirf testing mein "official jawab" (reference); user ko ship nahin.
4. 2–3 din ke test mein `einvoice-validator` Peppol 3.1.0 par fail ho to us hisse ke liye Java engine fallback.
5. Apna engine tab, jab asal test dikhaye ke maujooda engine rukawat hai.

`einvoice-validator` ka Peppol 3.1.0 test chal raha hai; nateeja `Pending`.

### Rules Aur License

- EN 16931 artifacts EUPL-1.2 (v1.2.3 tak Apache-2.0 the); latest 1.3.17 (2026-10-09). `Pakka`, [ConnectingEurope](https://github.com/ConnectingEurope/eInvoicing-EN16931).
- OpenPeppol repo mein koi LICENSE file nazar nahin aayi; redistribution ki ijazat `Pending` (OpenPeppol se tahreeri wazahat).
- KoSIT XRechnung configuration Apache-2.0. `Andaza` (Codex aur Gemini dono).
- Tajweez: Peppol aur XRechnung rules binary mein nahin; user ki machine par official source se download aur hash check. `Andaza`.
- XRechnung 3.0 kam az kam 2027-07-31 tak; 4.0 final Spring 2027. `Pakka`, [xeinkauf.de](https://xeinkauf.de/xrechnung/versionen-und-bundles/).
- Peppol 3.0.22 (hotfix) 2026-12-14 se lazmi; 3.1.0 mein 6 rules warning se fatal: `DE-R-T02`, `PEPPOL-COMMON-R054`, `R055`, `R056-1`, `R056-2`, `R057`. `Pakka`, release notes aur schedule.

## 5. Roles

V1 mein login ya accounts nahin; roles istemal ke tareeqe hain.

| Role | Kaun | Kya karta hai | Label |
| --- | --- | --- | --- |
| R1 Developer | German ERP/billing developer | Apni machine par invoice check, error samajhna, export theek karna | `Pakka` (owner) |
| R2 CI | Developer ki pipeline | Har build par sample invoices check; fail par build rokna | `Andaza` |
| R3 Support | Vendor ki support team | Developer ki report parh kar customer ko wajah batana | `Andaza` |

## 6. Safar

Command ke naam tajweez hain; pakke naam Stage 7 (`architect`).

1. **J1 Rejected invoice (R1):** invoice reject hui → `ispan check invoice.xml --profile peppol` → har ghalti par field (BT number), wajah aur fix ka ishara → export theek → dobara chala kar PASS.
2. **J2 Naya rules version (R1):** `ispan check invoice.xml --profile peppol --compare 3.1.0` → "aaj warning, 22 Feb 2027 se fatal" wali list field ke saath → fix ki planning.
3. **J3 CI (R2):** pipeline `ispan check samples/ --format json` chalati hai → fatal par exit code 1, adhoori jaanch par bhi build fail → JSON report artifact.
4. **J4 Pehli dafa (R1):** install → `ispan rules fetch` → rules official source se download aur hash check → offline bhi chalta hai.
5. **J5 Support (R3):** developer report bhejta hai → report mein engine, profile, rules version aur hash → wahi nateeja dobara banaya ja sakta hai.

## 7. Agar Aisa Ho To

- **Engine koi rule nahin chala saka:** nateeja "jaanch adhoori", PASS kabhi nahin; exit code non-zero.
- **Rules download nahin hue / hash na mila:** check nahin chalega; saaf message aur fetch ka command.
- **Offline:** pehle se fetch shuda rules se chale; report mein rules ki tareekh.
- **Unknown rule ID (wazahat nahin likhi):** asal rule text aur official link; andaze ka fix nahin.
- **Ghalat profile:** XRechnung invoice par sirf CEN check ho to bhi "XRechnung PASS" nahin; profile hamesha user ya invoice se saaf.
- **File XML nahin ya kharab:** exit code 2, kaunsi line par masla.
- **Bari directory:** har file ka alag nateeja aur aakhir mein ginti.

## 8. V1 / Baad Mein / Nahin

`Pakka` (owner ke jawab 2026-12-14) aur `Andaza` (Claude ki taqseem):

- **V1:** `ispan check` UBL aur CII par; profiles Peppol BIS 3.0.22 aur 3.1.0, XRechnung 3.0.2, EN16931; English wazahat (rule → BT field → wajah → fix ka ishara); version compare; adhoori jaanch alag; text aur JSON output; exit codes; rules fetch aur hash; report mein engine, profile aur rules version.
- **Baad mein:** German wazahat (owner: "thori der baad"); SARIF; web checker; hosted API; XRechnung 4.0; ZUGFeRD/Factur-X PDF; doosre mulk, Pakistan FBR samait (owner: baad mein).
- **Nahin:** invoice khud theek karna (owner: sirf ishara); invoices save karna (owner: kabhi nahin); invoice bhejna (Peppol access point nahin); invoice banana; tax ka mashwara.

## 9. Screens Ki Kachi List

CLI ke "screens": (1) `check` ki text report, (2) JSON report, (3) version compare report, (4) `rules` list aur fetch status, (5) help aur errors. Web checker ki screens baad ke phase mein.

## 10. Kamyabi Ka Naap

- **Demand:** 30 din ke test ki shartein (section 11). `Pakka` (owner: pehle test).
- **Durusti:** official test suites (CEN, Peppol, KoSIT) par reference ke muqable mein ghalat PASS zero. `Andaza`.
- **Wazahat:** test suites mein aane wale har fatal rule ki English wazahat. `Andaza`.
- **Kharcha:** sirf muft services aur owner ka server. `Pakka` (owner).

## 11. Mafrooze Aur Risks

Risk darja: Medium (owner, 2026-12-14), kyunke hosted version mein karobari data aayega.

1. **Demand:** teams `ispan` chalayengi. `Pending`.
2. **Engine:** `einvoice-validator` Peppol 3.1.0 par official nateeje deta hai. `Pending` (test chal raha hai).
3. **Ek maintainer:** `einvoice-validator` ka ek hi insani contributor; slot aur MIT fork se bachao. `Pakka` (contributors).
4. **License:** Peppol rules download kar ke chalana jaiz hai. `Pending` (OpenPeppol).
5. **Wazahat:** saaf zaban ki wazahat ghalat fix nahin sujhayegi. `Pending` (test).
6. **Waqt:** har chhe mahine rules update ke liye maintainer ka waqt. `Owner se tasdeeq`.

### 30 Din Ka Demand Test (Codex ki tajweez, owner manzoor)

- **Hafta 1:** 5 German billing/ERP teams se baat: aakhri rejection, aaj ka validator, waqt kitna laga.
- **Hafta 2:** 3 teams ke banaye hue (asal data ke baghair) cases par unka validator aur hamari report ki namoona wazahat.
- **Hafta 3:** 2 teams naye sample par bina samjhaye dobara chalayein.
- **Hafta 4:** kam az kam 1 team apni CI mein pilot chalaye.
- **Aage barhne ki shart:** 3 dohraye gaye asal masle, 2 dobara istemal karne wale, 1 CI trial, koi ghalat pass nahin. Na mile to bara build rok kar sirf wazahat layer.
- Logon se rabta owner ki ijazat se.

## 12. Idea Ke Nukte → Kahan

| Nukta | Section |
| --- | --- |
| Validator, errors ki wazahat | 4, 6, 8 |
| Peppol BIS 3.0, XRechnung, EN16931 | 4, 8 |
| Core library, CLI, rules pack | 4 (engine), 6, 8 |
| Web checker, hosted API | 8 (baad mein) |
| Sab open source, kamai | 11, 13 |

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
10. **Engine:** slot, V1 mein `einvoice-validator`, Java sirf testing aur zaroorat par fallback, apna engine baad mein. Manzoor ([ADR-002](../decisions/ADR-002-engine-slot.md)).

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
- Codex, Gemini aur Claude ki research reports aur Codex ki engine report (2026-12-14), repo se bahar; un ke baqi sources wahin.
