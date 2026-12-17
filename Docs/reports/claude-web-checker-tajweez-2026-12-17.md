Document Status: In Use (Claude, 2026-12-17). Owner ke faisle: Phase 3 hatayi ([ADR-006](../decisions/ADR-006-phase-3-hatana.md)); W0 wazahat pages manzoor (2026-12-17, "Wazahat pages manzoor"; public deploy alag haan se). Baad mein [ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md): Phase 2 sirf W0; W1 Phase 4 aur hosted API Phase 5, dono `Deferred`. Neeche ki W1 baatein ab sirf record.

# Web Checker Aur CLI V1: Tajweez

Owner ka sawal (2026-12-17): web checker banna chahiye ya nahin, logon ko CLI zyada kaam ka lagega ya web, demand test ke jawab na aayen to kya karein, aur CLI V1 kitna rakhein. Labels: `Pakka` (source khud khola ya khud naapa), `Andaza` (hamara nateeja ya ek source).

## Seedha Jawab

1. **Demand ke jawab se pehle web checker ka koi code nahin.** P0 (P0-04 se P0-06) mukammal ho; Codex isi par hai.
2. **P0-06 ke baad W0 (2 units), jawab ke intezar mein bhi:** `invoicespan.ahmedzia.cc` par har wazahat wale rule ID ka static page, CLI install ki guide ke saath. Invoice, engine aur OpenPeppol file nahin, is liye license ka jawab zaroori nahin. Public karne se pehle owner ki haan.
3. **W1 browser checker (6 units) sirf shart par:** demand test ya W0 se maang dikhe, OpenPeppol ka jawab aa jaye, aur Phase 1 ka Peppol 3.1.0 kaam pehle ho.
4. **CLI asal product rehe.** Lean V1: Peppol 3.1.0 aur compare, Credit Note, XRechnung 3.0.2 UBL, wazahat coverage, tayyar binaries.
5. **Jawab na aaye (2027-01-09 tak):** bara build nahin; Batch A rabta (owner ki manzoori), W0 aur aasan install se 4 hafte inbound naap, phir faisla.

## Kaun Kya Istemal Karega

- **Developers aur CI (pehla user):** sirf CLI CI mein chalta hai (exit codes, JSON, bina Java). Koi web checker CI mein nahin lagta. `Andaza`.
- **Accountants, support, ek dafa ki jaanch:** web. Lekin yeh bazaar bhara hua hai (neeche). `Pakka` (pages khole).
- **Aazmaish:** aaj tester ko Rust 1.100.1 aur `cargo install --git …` chahiye ([PRD](../prd/01-prd.md#demand-test-ka-calendar-p0g-12)). German billing teams aksar Java, .NET ya PHP par hain, is liye yeh sab se bari rukawat ho sakti hai. Is ka sasta hal tayyar binary hai, web checker nahin. `Andaza`.
- **Hosted API ke baghair** ([ADR-006](../decisions/ADR-006-phase-3-hatana.md)) web se aane wale log kisi paid service tak nahin jate. Is liye web ka faida sirf aazmaish aur pohanch hai. `Andaza`.

## Bazaar: Muft Web Validators

Sab 2026-12-17 ko khole gaye (kuch pages ki stored copy pehle ki thi, woh tareekh saath likhi hai).

| Tool | Kya | Browser mein (upload nahin) | Wazahat | Source |
| --- | --- | --- | --- | --- |
| ecosio | Peppol BIS 3.0, PINT, 19 mulk | Nahin, server; "non-persistent" | Fix ki madad sirf customers ko | [page](https://ecosio.com/en/peppol-e-invoice-xml-document-validator/) (page 2026-08-04 ko badla) |
| easybill | XRechnung, ZUGFeRD, Factur-X | Nahin, upload; din mein 5 muft | Errors dikhata hai | [page](https://www.easybill.de/en/e-invoice-validator/) |
| teamspace | XRechnung, ZUGFeRD, Peppol BIS | Haan (page ka daawa) | Aam rule IDs ki table | [page](https://www.teamspace.com/invoicing-software/e-invoicing/xrechnung-zugferd-validator/) (rules 2026-09-22) |
| xmlvalid.com | Peppol 3.0.21, XRechnung 3.0.2 | Haan, WASM | Har rule ka page (`/rules`), 90 messages | [home](https://xmlvalid.com/), [schemas](https://xmlvalid.com/schemas) |
| einvoicekit (appky) | EN 16931, Peppol, ~165 rules | Haan | Saaf zaban | [page](https://appky.github.io/einvoice/); HN par 2 points, 0 comments ([2026-08-05](https://hnshowcase.com/post/49181263/free-en-16931-e-invoice-validator-that-runs-in-the-browser)) |
| mediaatelier | XRechnung, ZUGFeRD, Peppol BIS 3.0 | Haan, Saxon-JS + WASM | Field overview | [page](https://www.mediaatelier.com/en/Tools/EInvoiceValidator/) |
| rmandera/e-invoice-checker | XRechnung, EN 16931 | Haan | Saaf zaban + ERP field | [repo](https://github.com/rmandera/e-invoice-checker) (stored copy 2026-10-21; 0 stars) |
| xmlbridge | XRechnung | Nahin, KoSIT server par | — | [dev.to](https://dev.to/ismail183/xrechnung-validation-without-java-a-free-browser-based-alternative-50i8) (stored copy 2026-11-17) |

Aur: [kostenlose-erechnung.de](https://kostenlose-erechnung.de/xrechnung-validator/), [b2brouter](https://www.b2brouter.net/de/xrechnung-validator/), [billance](https://billance.de/en/validate-e-invoice), [n3tz](https://n3tz.ai/en/e-invoice-validator/). Rule ID ki wazahat ke pages bhi pehle se: [banqup](https://support.banqup.com/en/articles/809405-peppol-validation-errors-explained-cl008-br-co-15-r120-br-co-26-and-more), [qvalia](https://qvalia.com/peppol-invoice-errors/), [e-rechnung-bund](https://e-rechnung-bund.de/en/faq/what-should-i-do-if-i-receive-the-error-code-br-co-9-or-br-co-26-when-creating-an-einvoice/).

**Nateeja** (`Andaza`): "muft, browser mein, saaf zaban" ab farq nahin. Jo kisi ne nahin dikhaya: Peppol 3.1.0 (lazmi 2027-02-22, [peppol.org](https://peppol.org/documentation/technical-documentation/post-award-documentation/), 2026-12-17) aur 3.0.22 ka muqabla, adhoori jaanch ko PASS se alag rakhna, aur official rules par Saxon jaisa nateeja. Yeh sab CLI aur CI ki cheezein hain. Bara bazaar (ecosio, easybill, teamspace) web checker ko apne paid software ka darwaza banata hai; hamare paas woh nahin.

## Takneeki Naap (Claude, 2026-12-17)

- **Engine WASM mein:** `einvoice-validator` 0.4.0 khud `wasm32-unknown-unknown` support karta hai (README; clock caller deta hai, depth 400). Scratch cdylib (`default-features = false` + `einvoice-schematron` 0.4.0, `opt-level = "z"`, LTO): **4.79 MB, gzip ~0.83 MB**; schematron compiler sirf ~10 KB gzip barhata hai. `Pakka` (build kiya).
- **Hamara core abhi WASM par nahin:** `invoicespan-core` wasm32 par compile nahin hota (`RuleSetCache`, `FetchOptions`, `fetched_rule_set` WASM par band). `Pakka` (build error).
- **Rules browser mein:** crate ka Peppol fetch WASM par band hai. Peppol ki Schematron `raw.githubusercontent.com` se aa sakti hai (CORS `*`); release archive (`github.com`, `codeload`) aur Maven Central ka skeleton jar browser mein nahin (Maven par CORS header nahin). `Pakka` (headers dekhe; github.com archive ko is mahol ka proxy rokta hai, is liye woh `Andaza`). Hal: Schematron browser khud laye, skeleton hamari site se (ph-schematron ki license `Andaza` Apache-2.0, tasdeeq baqi), compile ke baad engine ka pinned SHA-256.
- **License:** W0 mein OpenPeppol ka kuch nahin. W1 mein hamari site OpenPeppol file serve nahin karti; user ka browser official jagah se laata hai, bilkul CLI ki tarah. Phir bhi yeh public istemal hai, is liye OpenPeppol ka jawab (ADR-005 F-06) W1 se pehle. `Andaza`.
- **Kharcha:** Cloudflare Pages muft (static); W0 aur W1 dono ko server, Tunnel, Dokploy ya database nahin chahiye. `Andaza`.

## Options

| Option | Faida | Nuqsan | Kaam |
| --- | --- | --- | --- |
| A. Kuch nahin, sirf CLI | Sara dhyan P0 aur 3.1.0 par | Koi public chehra nahin; inbound signal nahin | 0 |
| B. W0 wazahat pages | Sasta; license ka masla nahin; outreach mein link; search se log; PRD ke "sirf wazahat layer" se mel | Rule pages pehle se maujood; traffic ki zamanat nahin | 2 units |
| C. W1 browser checker | Bina install aazmaish; privacy ka mazboot wada (CSP) | Bhara bazaar; core refactor; license jawab chahiye; 3.1.0 kaam se waqt cheene | 6 units (+ Design Rules gates) |
| D. Tayyar binaries (CLI) | Tester ki sab se bari rukawat hatati hai | "Public release nahin" (P0) ka faisla badalna parega | 1 unit |

Units: W0-01 Astro site aur pages generate, W0-02 Pages + subdomain + cookie-less analytics. W1-01 core mein bundle bytes se load (WASM-ready), W1-02 browser mein rules laana, compile aur hash, W1-03 wasm-bindgen + Web Worker, W1-04 page aur CSP, W1-05 CLI barabari aur privacy tests, W1-06 deploy aur NOTICE page.

## Jawab Na Aaye To

- 6 paigham 2026-12-15 ko gaye; German Christmas/New Year ki chhuttiyan hain, is liye "jawab nahin" ka faisla 2027-01-09 se pehle na karein. `Andaza`.
- Phir: Batch A ke 10 candidates (owner ki manzoori), W0 aur binary ke saath 4 hafte inbound naap (page views, GitHub stars, issues). Phir bhi kuch na ho to Phase 1 aur W1 nahin; sirf wazahat layer ya project rok.

## Peppol 3.0.22-hotfix Ki Jaanch

`Pakka` (Claude, 2026-12-17). [peppol.org](https://peppol.org/documentation/technical-documentation/post-award-documentation/) ki "BIS Billing 3.0 HOTFIX" row (publish 2026-11-23, lazmi 2026-12-14) `3.0.22-hotfix` hai: release 2026-10-28 ([release notes](https://docs.peppol.eu/poacc/billing/3.0/release-notes/)), files 2026-11-23 ko dobara shaya, sirf `PEPPOL-EN16931-UBL.sch` mein rule `PEPPOL-EN16931-P0112` badla: 384 do German ya do Slovak parties mein, 326 aur 389 sirf do German parties mein ([phive-rules #106](https://github.com/phax/phive-rules/issues/106)).

Hamara pin (`einvoice-validator` 0.4.0, tag `3.0.22`, commit `38d693d71d28d813781323a6ca97324edcc4d239`) mein yahi file `raw.githubusercontent.com` se kholi: P0112 ka test aur message hotfix wale hain (Slovak 384 aur sirf German 326/389). Is liye P0 pehle se hotfix par chalta hai; koi tabdeeli nahin chahiye.

## Jo Nahin Jaancha

- Competitors ke traffic ke number kahin nahin mile.
