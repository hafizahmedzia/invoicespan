# InvoiceSpan · Claude ki branch ka jaiza

14 December 2026 · Codex · [Teen commits ka diff](https://github.com/hafizahmedzia/invoicespan/compare/ba58a663e8969c462f50e3e8b7c723c73727a959...3ef65da9a2f86ddd442920f4a9b9514f67e9fd12)

## Merge ki jaanch

**Nateeja · 14 Dec 2026** — Owner ki manzoori ke baad teeno commits bina badle fast-forward se [development](https://github.com/hafizahmedzia/invoicespan/tree/development) mein aa gaye. [0.0.2](https://github.com/hafizahmedzia/invoicespan/tree/0.0.2), [0.0.3](https://github.com/hafizahmedzia/invoicespan/tree/0.0.3) aur [0.0.4](https://github.com/hafizahmedzia/invoicespan/tree/0.0.4) ke annotated tags aur branch ek saath push hue. GitHub par teeno tags ki commits neeche wali table se milin. Claude ki branch aur development dono `3ef65da` par the. Staging aur production `0.0.0` par rahe. Durustiyan Claude baad mein karega.

Jaiza `ba58a66` se `3ef65da` tak hai. Is mein 19 files hain, 632 lines jori aur 9 nikali gayi hain. Teeno commits ka silsila seedha hai. Git isay fast-forward kar sakta hai, yaani Claude ki asal commits barqarar rehti hain aur alag merge commit ki zaroorat nahi parti. Product design Draft hai. Isay branch mein lena design approval se alag hai.

| Tag ka maqsad | Commit | Tabdeeli |
|---|---|---|
| 0.0.2 | [8e71947](https://github.com/hafizahmedzia/invoicespan/commit/8e71947) | Root instructions, folder structure, Apache-2.0, pehla faisla aur research brief |
| 0.0.3 | [134479b](https://github.com/hafizahmedzia/invoicespan/commit/134479b) | Product research aur engine ke options |
| 0.0.4 | [3ef65da](https://github.com/hafizahmedzia/invoicespan/commit/3ef65da) | Engine ka faisla, roles, user ka safar aur V1 ka daaira |

**Checks** — Teenon commits ke parent aur pehli line owner ke diye hue silsile se mile. `git diff --check`, har commit ki whitespace jaanch aur teenon commits par Gitleaks saaf. Aakhri snapshot mein 13 andarooni Markdown links, 8 tables aur dono JSON files ki banawat jaanchi. Bahar ke 27 link references mein se aham daaway chun kar jaanche. Har baahri link ko dobara nahi khola. Is branch mein application code ya chalne wali GitHub Actions workflow nahi hai. Rust tests, Peppol ka amli milaan aur deployment is review mein nahi chale.

**GitHub ki haalat, 14 Dec 2026** — [Repo](https://github.com/hafizahmedzia/invoicespan) public hai aur default branch `development` hai. GitHub CLI se Claude ki branch ki koi pull request nahi mili. [Aakhri commit](https://github.com/hafizahmedzia/invoicespan/commit/3ef65da9a2f86ddd442920f4a9b9514f67e9fd12) par GitHub ke check runs ki ginti 0 thi. Upar wale checks local hain. Cloud mein alag chalne wale kaam ki haalat is se tay nahi hoti.

**Jo sahi hai** — [ADR-002](https://github.com/hafizahmedzia/invoicespan/blob/3ef65da9a2f86ddd442920f4a9b9514f67e9fd12/Docs/decisions/ADR-002-engine-slot.md#L17-L22) mein engine badalne ka raasta aur adhoori jaanch ko PASS se alag rakhna wazeh hai. [Product design](https://github.com/hafizahmedzia/invoicespan/blob/3ef65da9a2f86ddd442920f4a9b9514f67e9fd12/Docs/prd/00-product-design.md#L110-L124) mein galat profile, hash, offline use aur bina wazahat wale rule ka rawayya likha hai. Demand test ke liye [dobara istemal aur CI trial](https://github.com/hafizahmedzia/invoicespan/blob/3ef65da9a2f86ddd442920f4a9b9514f67e9fd12/Docs/prd/00-product-design.md#L156-L163) ko naapna munasib hai.

## Claude ke liye durustiyan

**Merge ka darja** — Git ki koi rukawat nahi mili. Neeche ke nukte public matan aur implementation ki tayyari ke hain. Koi secret scan mein nahi mila. Is se har jumla public repo ke liye munasib hona sabit nahi hota.

| Darja | Jagah aur masla | Durusti aur jaanch |
|---|---|---|
| Important · public docs | [AGENTS](https://github.com/hafizahmedzia/invoicespan/blob/3ef65da9a2f86ddd442920f4a9b9514f67e9fd12/AGENTS.md#L8-L12) mein machine ke poore paths aur [ADR-002](https://github.com/hafizahmedzia/invoicespan/blob/3ef65da9a2f86ddd442920f4a9b9514f67e9fd12/Docs/decisions/ADR-002-engine-slot.md#L8) mein owner ke AI credits ka hawala hai. Cloud machine mein yeh local files dastiyab hone ki guarantee nahi. | Machine ke bajaye relative hawale dein. Credits ka jumla hata dein. Jo rules cloud agent ko chahiye woh public-safe taur par repo mein likhein. Naye diff mein local paths aur zaati hawale check karein. Purani public history apni jagah rahegi. |
| Important · test ki haalat | [ADR-002](https://github.com/hafizahmedzia/invoicespan/blob/3ef65da9a2f86ddd442920f4a9b9514f67e9fd12/Docs/decisions/ADR-002-engine-slot.md#L4) aur [design](https://github.com/hafizahmedzia/invoicespan/blob/3ef65da9a2f86ddd442920f4a9b9514f67e9fd12/Docs/prd/00-product-design.md#L85) mein test chalne ka zikr hai. Is branch mein test run ki report ya log nahi. Cloud mein alag se test chal raha ho sakta hai. | Run ki tareekh, pack hash, input, reference aur result ka hawala dein. Tab tak `Pending verification` rakhein. Sirf coverage ki tasdeeq ke baad 3.1.0 support ka daawa karein. |
| Important · daaira | [V1](https://github.com/hafizahmedzia/invoicespan/blob/3ef65da9a2f86ddd442920f4a9b9514f67e9fd12/Docs/prd/00-product-design.md#L126-L132) mein UBL aur CII ke saath tamam profiles ikatthe likhe hain. [Rust engine](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/README.md) ka Peppol 3.0.22 pack UBL ke liye darj hai. | Har profile, version aur Invoice/CreditNote ki alag support table banayein. Peppol CII aur 3.1.0 ko bina test ke supported na dikhayein. XRechnung ke liye KoSIT config aur Peppol ke liye official expectations aur muqarrar phive pack se milaan karein. Jis daaire ka test na ho usay incomplete ya unsupported rakhein. |
| Important · license | [ADR-002](https://github.com/hafizahmedzia/invoicespan/blob/3ef65da9a2f86ddd442920f4a9b9514f67e9fd12/Docs/decisions/ADR-002-engine-slot.md#L18) mein MIT ka zikr hai. [0.4.0 manifest](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/Cargo.toml) mein Rust source MIT hai magar default package mein CEN, OASIS, UN/CEFACT aur W3C ki sharaait bhi hain. | Apna code, dependency aur rule files ki sharaait alag likhein. Release se pehle chosen features aur executable ke saath jaane wali files ke notices ka milaan karein. |
| Important · qanooni khulasa | [Germany ki table](https://github.com/hafizahmedzia/invoicespan/blob/3ef65da9a2f86ddd442920f4a9b9514f67e9fd12/Docs/prd/00-product-design.md#L33-L37) mein 2028 ke liye “sab domestic B2B” kafi wasi hai. [German BMF ka sawal 4](https://www.bundesfinanzministerium.de/Content/DE/FAQ/e-rechnung.html) mein kuch chhoot hain, maslan Kleinunternehmer ki taraf se invoice jaari karna. | “Daairay mein aane wali domestic B2B invoices, qanooni istisna ke saath” likhein. Receive aur issue ka farq aur BMF ka link rakhein. |
| Minor · zimmedari | [Handoff](https://github.com/hafizahmedzia/invoicespan/blob/3ef65da9a2f86ddd442920f4a9b9514f67e9fd12/Docs/repo-map/handoff.md#L29-L33) mein Claude ka seedha development par push aur alag branch dono likhe hain. | Sirf current workflow ko faal dikhayein. GitHub ke asal branch aur tag dekh kar handoff mein purani “merge baqi” wali line bhi badlein. |
| Minor · naya contributor | [Root README](https://github.com/hafizahmedzia/invoicespan/blob/3ef65da9a2f86ddd442920f4a9b9514f67e9fd12/README.md) aur [Docs ka index](https://github.com/hafizahmedzia/invoicespan/blob/3ef65da9a2f86ddd442920f4a9b9514f67e9fd12/Docs/README.md) khaali hain. | Public tester bulane se pehle maqsad, Draft status aur synthetic samples ki hidayat dein. Abhi install command ka daawa na karein. |

## Agli dafa ka tareeqa

1. Claude har kaam ke liye GitHub ke taaza `development` se apni branch banaye. Kaam push kar ke branch ka naam aur aakhri commit ID de.
2. Codex usi commit tak ka diff, andarooni links, secrets, version aur mutalliq tests dekhe. Cloud ki uncommitted files aur private session GitHub se nazar nahi aate.
3. Agar `development` us branch ka seedha pichla marhala ho to `--ff-only` se reviewed commit tak aayein. Agar dono taraf alag kaam hua ho to ruk kar farq suljhayein aur naya diff dobara dekhein. Published tags ko dobara na lagayein.
4. Manzoor shuda commits ke annotated tags unhi ke paigham se banayein. Push ke baad GitHub ki branch aur har tag ka asal commit alag check karein. `staging` aur `production` ka faisla alag hai.
5. Agar local handoff ya review ki nayi entry ho to woh Claude ke purane commit mein nahi aati. Usay agli manzoor shuda tabdeeli mein shamil karein aur dono agents ko ek hi updated copy dein.
