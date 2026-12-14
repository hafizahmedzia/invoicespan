Document Status: Draft. Research hissa likha gaya (Claude, 2026-12-14); UX design (roles, safar, V1) owner ke jawabon ke baad.

# InvoiceSpan — Product Design

Labels: `Pakka` (official ya primary source, Claude ne 2026-12-14 ko khud khola), `Andaza` (ek source ya hamara nateeja), `Owner se tasdeeq`, `Pending`. Har project ka apna daawa "project ka daawa" likha hai; hum ne usay chala kar nahin dekha.

## 1. Idea Aur Hamari Samajh

Owner (2026-12-14): open-source toolkit jo e-invoices check kare aur errors saaf zaban mein samjhaye. Poora project abhi design, build phases mein. Phase 1: Rust core library, `ispan` CLI, rules pack (Peppol BIS 3.0, XRechnung, EN16931). Baad mein: web checker (Astro, Cloudflare Pages) aur hosted API (owner ka server). Sab open source; kamai hosted version aur support se.

Samajh (5 lines):

1. EU mein e-invoice bhejne wale developers ko validator ke errors (rule ID, XPath, Schematron text) samajh nahin aate.
2. Rust mein tez validators 2026 mein aa chuke hain; tezi ab farq nahin, samjhana farq hai.
3. InvoiceSpan maujooda official rules par chalega aur har error ko field, wajah aur agle qadam mein badlega.
4. Rules har chhe mahine badalte hain; "naye rules mein meri invoice ka kya hoga" bhi InvoiceSpan batayega.
5. Pehle 30 din mein demand naapi jayegi, phir bara build.

## 2. Masla Aur Aaj Ka Tareeqa

- Teams KoSIT Validator (Java), phive (Java library), Mustang (Java) ya online validators (ecosio, peppol.helger.com) chalati hain. `Andaza` (Codex aur Gemini dono).
- Errors raw rule text aur XPath mein aate hain; KoSIT mein German message ki maang ([issue #108](https://github.com/itplr-kosit/validator-configuration-xrechnung/issues/108), Dec 2024) aur Mustang mein German/French messages ki maang ([#1344](https://github.com/ZUGFeRD/mustangproject/issues/1344), Nov 2026). `Andaza` (Codex ne khola; Claude ne nahin).
- Rule version badalne se wahi file pass se fail ho jati hai ([Mustang #1027](https://github.com/ZUGFeRD/mustangproject/issues/1027), Sep 2026). `Andaza` (Codex).
- KoSIT par rule crash ke bawajood "valid" dikhne ka case ([#214](https://github.com/itplr-kosit/validator/issues/214), Nov 2026): "jaanch adhoori" ko pass na samjhna. `Andaza` (Codex aur Gemini dono).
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

- ViDA (Directive 2025/516): 2030-07-01 se intra-EU cross-border B2B structured e-invoice aur digital reporting. `Andaza` (Codex aur Gemini dono, [EUR-Lex](https://eur-lex.europa.eu/eli/dir/2025/516/oj/eng); Claude ne nahin khola).
- Belgium 2026 (Peppol), France 2026–2027, Poland KSeF 2026: Gemini ke secondary sources. `Pending` (official link nahin khula).

### Log

| Group | Kyun | Label |
| --- | --- | --- |
| German ERP, billing aur integration developers | Export ke errors aur rules update; CLI aur CI unka tool | `Andaza` (dono reports); pehla user `Owner se tasdeeq` |
| ERP / accounting software vendors aur support | Har rule update par regression test; customer ko wajah samjhana | `Andaza` |
| DevOps / CI | Bina Java chhota tool, exit codes, JSON/SARIF | `Andaza` (Gemini) |
| Accountants | CLI nahin chalate; web checker ya HTML report ke user | `Andaza` (dono reports) |

## 4. Field Ki Apps

### Teenon Reports Ka Muqabla

- **Sab mutafiq:** Rust mein teen validators maujood hain; raw error text masla hai; Peppol ki apni rule files ka license wazeh nahin; Germany ki tareekhein upar wali.
- **Farq 1 (Peppol 3.1.0 ki tareekh):** Codex: publish 23 Nov 2026, lazmi 22 Feb 2027. Gemini: 2 Dec 2026 aur 24 Feb 2027. Official schedule aur release notes Codex ki tareekhein dikhate hain. `Pakka`, [release notes](https://docs.peppol.eu/poacc/billing/3.0/2026-Q4/release-notes/), [OpenPeppol schedule](https://peppol.org/documentation/technical-documentation/post-award-documentation/).
- **Farq 2 (Promaris ka test):** Gemini: 8,357 invoices par KoSIT 1.6.3 se mel. README ki jo copy Claude ne parhi (14 Oct 2026) us mein 255 documents aur KoSIT 1.6.1 hai. `Pending` (naya README dobara dekhna).
- **Farq 3 (hupe1980 ke rules):** Gemini 338, README 334. `Andaza`; farq chhota hai.
- **Sirf Codex:** InvoiceLint aur E-Invoice Checker jaisi paid ya hosted services jo wazahat bechti hain. `Andaza` (Claude ne nahin khola).
- **Sirf Gemini:** `oxixml` Rust XSLT engine, grants (Prototype Fund mein Germany residency shart, NLnet ki AI policy). `Andaza`.

### Rust Validators (Claude ne khole, 2026-12-14)

| Project | Kya karta hai | Kya nahin karta | Label |
| --- | --- | --- | --- |
| [einvoice-validator](https://github.com/einvoice-validator/einvoice-validator) 0.4.0 (2026-11-10) | Apna pure-Rust XSLT/XPath engine; CEN 1.3.17 built in; Peppol 3.0.22, XRechnung 3.0.2, Factur-X `rules fetch` se download aur hash check; JSON/SVRL; exit codes 0–3; library + CLI | Error sirf rule ka asal matn aur XPath; koi saaf wazahat ya fix hint nahin; Peppol 3.1.0 abhi nahin | `Pakka`; Saxon-HE se 100% mel aur 2.5× tezi project ka daawa |
| [Promaris xrechnung-zugferd-validator](https://github.com/Promaris-Service/xrechnung-zugferd-validator) | Original KoSIT aur Mustang artifacts `oxixml` par; XRechnung, ZUGFeRD, Factur-X; WASI; artifacts andar | Peppol nahin; wazahat nahin; ek commit, koi release nahin, 0 stars | `Pakka` (14 Oct copy); code MIT OR Apache-2.0 |
| [hupe1980/en16931](https://github.com/hupe1980/en16931) | 334 rules Rust mein dobara likhe; `explain` (rule kya kehta hai), `diff` (do invoices ka farq) | Official Schematron nahin chalata, is liye har rules update par drift ka khatra; official validator se mel ka daawa nahin | `Pakka`; MIT OR Apache-2.0 |

### InvoiceSpan Ki Jagah (Wedge)

Koi bhi tool yeh teen kaam ek saath nahin karta: (1) official rules par saaf zaban ki wazahat aur agla qadam, (2) rules version badalne ka asar ("is invoice ka nateeja 3.1.0 mein kya hoga"), (3) adhoori jaanch ko pass se alag dikhana. `Andaza` (teenon reports aur Claude ki jaanch).

### Bara Faisla: Apna Engine Ya Maujooda Engine Par Layer

**Tajweez (`Andaza`, faisla `Owner se tasdeeq`, tafseel Stage 7 `architect`):** Apna XSLT engine nahin. InvoiceSpan ek "engine adapter" ke peeche maujooda pure-Rust engine chalaye; pehla umeedwar `einvoice-validator` (MIT, Peppol aur XRechnung dono, rules fetch wala license-safe tareeqa). Doosra umeedwar `oxixml`. Saxon-HE ya KoSIT sirf tests mein reference ke taur par.

Wajah:

- XSLT 2.0 engine banana mahinon ka kaam hai aur doosre do projects yeh kar chuke hain; hamara waqt wazahat par lage.
- Official rules chalane se drift nahin (hupe1980 wala khatra nahin).
- Adapter se engine badalna mumkin; zaroorat pare to MIT code fork ho sakta hai.

Khatre: `einvoice-validator` abhi 0.4.0 (API badal sakti hai), Peppol 3.1.0 support baqi, maintainers ka pata nahin. Is liye Stage 7 se pehle ek spike: official test suites (KoSIT, CEN, Peppol 3.1.0) par engine aur Saxon ka milaan.

### Rules Aur License

- EN 16931 artifacts EUPL-1.2 (v1.2.3 tak Apache-2.0 the); latest 1.3.17 (2026-10-09). `Pakka`, [ConnectingEurope](https://github.com/ConnectingEurope/eInvoicing-EN16931).
- OpenPeppol repo mein koi LICENSE file nazar nahin aayi; redistribution ki ijazat `Pending` (OpenPeppol se tahreeri wazahat). `Pakka` (repo khola).
- KoSIT XRechnung files Apache-2.0. `Andaza` (Codex aur Gemini dono).
- Tajweez: Peppol aur XRechnung rules binary mein nahin; user ki machine par official source se download aur hash check (einvoice-validator jaisa). `Andaza`.
- XRechnung 3.0 kam az kam 2027-07-31 tak; 4.0 ki pehli version 15.09.2026, final Spring 2027. `Pakka`, [xeinkauf.de](https://xeinkauf.de/xrechnung/versionen-und-bundles/) (2026-10-16).
- Peppol 3.1.0 mein 6 rules warning se fatal: `DE-R-T02`, `PEPPOL-COMMON-R054`, `R055`, `R056-1`, `R056-2`, `R057`. `Pakka`, release notes. Yeh version-asar feature ki pehli misaal hai.

## 5. Roles

Pending: owner ke sawal 1, 3, 7 ke jawab ke baad (R1 tajweez: German ERP developer).

## 6. Safar

Pending: roles ke baad.

## 7. Agar Aisa Ho To

Pending. Research se pehli haalatein: rule engine ruk jaye (adhoori jaanch); rules download na ho (offline); naya rules version purani invoice ko fail kare; unknown rule ID (asal matn aur official link, andaze ka fix nahin).

## 8. V1 / Baad Mein / Nahin

Pending (owner). Tajweez: V1 = Peppol BIS 3.0 (3.0.22 aur 3.1.0) aur XRechnung 3.0, UBL aur CII, English wazahat, CLI aur JSON. Baad mein: German wazahat, SARIF, web checker, hosted API, XRechnung 4.0, doosre mulk.

## 9. Screens Ki Kachi List

Pending (CLI ke liye commands aur report ki shakal; web checker baad ke phase mein).

## 10. Kamyabi Ka Naap

Pending (owner). Tajweez: 30 din ke test ke nateeje (section 11).

## 11. Mafrooze Aur Risks

1. **Demand:** teams maujooda validator ki jagah ya saath `ispan` chalayengi. `Pending`; kisi team ne abhi tasdeeq nahin ki.
2. **Engine:** maujooda Rust engine Peppol 3.1.0 aur XRechnung par official nateeje deta hai. `Pending` (spike).
3. **License:** Peppol rules ko download kar ke chalana jaiz hai. `Pending` (OpenPeppol).
4. **Wazahat:** saaf zaban ki wazahat ghalat fix nahin sujhayegi. `Pending` (test).
5. **Waqt:** har chhe mahine rules update ke liye maintainer ka waqt hai. `Owner se tasdeeq`.

### 30 Din Ka Demand Test (Codex ki tajweez, Claude mutafiq)

- **Hafta 1:** 5 German billing/ERP teams se baat: aakhri rejection, aaj ka validator, waqt kitna laga.
- **Hafta 2:** 3 teams ke banaye hue (asal data ke baghair) cases par unka validator aur hamari report ki namoona wazahat.
- **Hafta 3:** 2 teams naye sample par bina samjhaye dobara chalayein.
- **Hafta 4:** kam az kam 1 team apni CI mein pilot chalaye.
- **Aage barhne ki shart:** 3 dohraye gaye asal masle, 2 dobara istemal karne wale, 1 CI trial, koi ghalat pass nahin. Na mile to bara build rok kar sirf wazahat layer.
- Logon se rabta owner ki ijazat se. `Owner se tasdeeq`.

## 12. Idea Ke Nukte → Kahan

| Nukta | Section |
| --- | --- |
| Validator, errors ki wazahat | 4 (wedge), 8 |
| Peppol BIS 3.0, XRechnung, EN16931 | 4 (rules) |
| Core library, CLI, rules pack | 4 (faisla), 8 |
| Web checker, hosted API | 8 (baad mein) |
| Sab open source, kamai | 11, 13 |

## 13. Owner Ke Sawal

`Owner se tasdeeq`. Har sawal ke saath tajweez.

1. **Pehla user:** developers, ERP companies ya accountants? Tajweez: German ERP aur billing developers (dono reports bhi yahi kehti hain).
2. **Wazahat ki zaban:** sirf English ya German bhi? Tajweez: V1 English, German jaldi baad (German ki maang ke ishare hain).
3. **Fix:** sirf batana, fix ka ishara, ya khud theek karna? Tajweez: fix ka ishara; khud theek karna nahin.
4. **Invoice data:** web aur hosted version invoices kabhi save nahin karenge? Tajweez: kabhi nahin.
5. **Phase 1 kab tak:** 1 mahina, 3 mahine ya koi jaldi nahin? Tajweez: pehle 30 din ka demand test.
6. **Mahana kharcha:** sirf muft services aur apna server? Tajweez: haan.
7. **Contributions:** bahar walon ke PRs shuru se ya Phase 1 ke baad? Tajweez: issues shuru se, PRs Phase 1 ke baad.
8. **Risk darja:** Tajweez Medium (hosted version mein karobari data).
9. **Doosre mulk (Pakistan FBR waghera):** baad mein? Tajweez: baad mein.
10. **Engine:** apna engine nahin, maujooda Rust engine par layer (section 4)? Tajweez: haan, spike ke baad pakka.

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
- Codex aur Gemini ki research reports (2026-12-14), repo se bahar; un ke baqi sources wahin.
