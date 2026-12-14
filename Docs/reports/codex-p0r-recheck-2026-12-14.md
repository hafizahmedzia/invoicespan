Document Status: In Use (14 December 2026, P0-00d ki jaanch ka record)

# InvoiceSpan · P0-00d ki report

**P0-01 abhi ruka rahe.** Saat mein se **4 hal band, 3 adhoore, 0 ghalat** mile. Aik Blocker hai. Engine seedhi ghalti de to usi file ke liye JSON mein ek jagah khaali list aur doosri jagah kam az kam ek entry laazmi hai. Do aur masle tests ki sharton aur waqt ke hain. Saaton sawalon ka faisla owner ke paas hai.

## Jaanch ki had

[Pichli report](codex-p0-gap-recheck-2026-12-14.md), [Claude ka jawab](claude-p0-recheck-fixes-2026-12-14.md), [P0-00d ki brief](../briefs/codex-p0-build-2026-12-14.md#p0-00d-p0r-ki-dobara-jaanch) aur [`git diff 0.0.10 0.0.11`](https://github.com/hafizahmedzia/invoicespan/compare/0.0.10...0.0.11) milaye. 17 files mein 251 lines aayin aur 121 nikleen. Neeche line numbers `8fa1f77` ke hain. “Band” ka matlab hai ke docs mein us masle ka hal aur jaanch ka tareeqa mil gaya. Chalti app ke tests abhi baqi hain.

**Hawale** — [A1 engine](../architecture/01-system-architecture.md), [A2 JSON](../architecture/02-data-model.md), [A3 privacy](../architecture/03-security-architecture.md), [A4 commands](../architecture/04-api-contracts.md), [A5 terminal](../architecture/05-ui-design-system.md), [R Phase 0](../roadmap/phase-00-roadmap.md), [P2 roles](../prd/02-roles-permissions.md), [P3 qaiday](../prd/03-business-rules-state-machines.md).

## Saat hal

| ID | Haal | Saboot aur nateeja |
| --- | --- | --- |
| P0R-01 | Band | A3 43–62, A2 85–87, A4 91–94, A5 27 aur R 37–38 mein masked file aur folder ke liye `#n`, `path: null` aur stdin ki alag pehchan hai. Naam kharab XML par bhi chhupta hai. Trim aur beech ki faaltu khaali jagah hata kar dono shaklein test hongi. Sawal 7 Pending hai. |
| P0R-02 | Band | A1 101–107, 140–147 aur R 29–30 mein pehle har laazmi jaanch, phir rule ID aur darja milte hain. Adhoora case, ghalat darja, khaali set, be-nateeja tawaqqo ya be-wajah chhora case job rokte hain. Dono nakami tests ab wazeh hain. |
| P0R-03 | Adhoora | A2 11–14, 81–144 mein pack aur file alag hue. R1, panic, R4, khaali summary aur cache folder na milne ka hal hai. D6 aur D7 ka takraao P0S-01 mein hai. |
| P0R-04 | Adhoora | A4 105–113 aur R 33–35, 60–61 mein purani download, marammat, do renames aur offline haalat theek hain. Ghalat hash par poore run mein network ki koshish zero hone ki shart har case mein sahi nahi. P0S-02. |
| P0R-05 | Band | P2 10–15, P3 BR-08/12/13, A2 9, A3 62–69 aur [CLI hidayat](../../cli/AGENTS.md) 27–28 mein manzoor maqsad aur tareeqe ki tajweez alag hain. |
| P0R-06 | Adhoora | R 21–22, 31–39 mein R4 aur `--show-values` P0-03 mein saath hain. P0-02 mein flag R1 par rukta hai. Test 4 ki panic wali shart ab bhi pehle unit mein aa rahi hai. P0S-03. |
| P0R-07 | Band | A2 90 mein `checks` ki row ke khaane durust hain. `0.0.11` ki 51 Markdown tables mein column ki ginti ka koi farq nahi mila. |

## Claude ke teen ikhtilaf

1. **File ka naam kis ka faisla hai — Claude ka ehtiyaat durust hai.** [Product design](../prd/00-product-design.md) 194–196 mein terminal aur JSON ki masking aur logs ki ijazat alag likhi hain. Logs mein naam ki gunjaish se report mein naam dikhana laazmi nahi hota. `#n` ko `Candidate` likhna aur sawal 7 khula rakhna durust hai. Yeh owner ki taraf se koi intikhab nahi.
2. **Haisiyat kab likhni thi — Claude ki tabdeeli durust hai.** Meri pehli tajweez mein jawab ke baad labels milane ka zikr tha. Maqsad pehle se tay hai, tareeqa abhi khula hai. Dono ki haisiyat abhi likhne se jhooti manzoori ka khatra kam hua. Sawal 1 aur 4 Pending hain.
3. **Stylesheet kahan hatani hai — Claude ki durusti qabool hai.** [Cache ki jaanch](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/cache.rs#L124-L162) asal file na milne par pack `Invalid` karti hai. Tab R6 par exit 5 hai. D7 aur jhoota `success` jaanchne ke liye sirf test mein mili report se stylesheet ki entry hata kar exit 3 aur conformance ki nakami dekhni hogi. Meri pichli tajweez mein yeh farq wazeh nahi tha. A1 140,147 par amal karte waqt adapter ke andar ka `#[cfg(test)]` test usi library mein rakhein. [Cargo ke mutabiq](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#integration-tests) `core/tests/conformance.rs` alag compile hota hai aur library ka public hissa istemal karta hai. Test ke liye public API badalne ki zaroorat nahi.

## Hal se mutalliq baqi takraao

### P0S-01 · Blocker · D6 par engine ki ghalti aur D7 ki adhoori report

**Saboot** — A4 62–63, A1 101–107 aur 119–124, A2 90 aur 102, A5 27. D6 mein engine `Internal` de to `ENGINE_FAILED`, verdict `INCOMPLETE` aur exit 3 milte hain. A2 90 ke mutabiq `checks: []` hai. A2 102 isi verdict mein kam az kam ek `FAILED` ya `NOT_RUN` maangti hai. [Engine ka source](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/validator.rs#L570-L599) bhi seedhi ghalti aur wapas aayi adhoori report mein farq karta hai. Jahan report hi na mili ho wahan kisi khaas stylesheet ko nakam kehna andaza hoga.

**Claude, P0-00d band karne se pehle** — A2 102 ki shart sirf D7 ki wapas aayi report par lagayein. A5 mein D6 ka saada paigham aur D7 ki maloom jaanchon ke naam alag karein. A2 90 mein ghaib stylesheet ke `NOT_RUN` par `sha256: null` wazeh karein. Pack mein likha hash `profile.rules` mein rahe. [Engine](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L246-L278) report wali `FAILED` entry ka hash deta hai.

**Codex, P0-02** — Do alag JSON nateeje milayein. D6 `Internal` par khaali `checks` aur `ENGINE_FAILED`. D7 par schema aur dono stylesheets ki teen entries, kam az kam ek `FAILED` ya `NOT_RUN` aur error `INCOMPLETE`. Dono ka exit 3. D6 ka `NotXml` pehle ki tarah `INPUT_ERROR` aur exit 2 rahe.

### P0S-02 · Important · Ghalat local hash par network ka wada kis file tak hai

**Saboot** — A4 106 aur R 34,60. Engine [pehle archive aur phir skeleton](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L245-L254) leta hai. [Har file ke liye alag talash](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L408-L447) hoti hai. Agar archive local aur purani download dono mein ghayab ho, to pehle woh network se aa sakta hai. Us ke baad local skeleton ka ghalat hash mile to exit 5 ho sakta hai. Us skeleton ke liye network dobara nahi aazmaya jata. Poore run mein zero network wali jaanch yahan sahi rawayye ko bhi fail kar sakti hai.

**Claude aur Codex, P0-02 se pehle** — R Test 5 mein pehle se tayyar pack ki jagah `Missing` se shuru karein. Pehli file ka hash ghalat, ya pehli file local aur durust aur doosri ghalat ho to zero network janchein. Doosre case mein archive network se milne dein aur tasdeeq karein ke ghalat local skeleton ko dobara download nahi kiya gaya. Pehle se `Cached` pack ka test alag rahe.

### P0S-03 · Important · Panic ka test kis unit mein chalega

**Saboot** — R 21 mein P0-02 par Tests 1–5 se sirf R4 nikalta hai. R 32 ka Test 4 panic par khaali stdout bhi maangta hai. Panic sambhalne ka kaam aur us ka Test 7 R 22,39 mein P0-03 par hain. Is liye pehle unit ki kamyabi ki shart ka ek hissa waqt se pehle aa gaya.

**Claude, P0-02 se pehle** — R 21–22,32 mein R4, `masked: false` aur panic wali jaanch P0-03 mein saath likhein. R1 ka khaali stdout P0-02 mein rahe. OS ke achanak rokne ko tay-shuda JSON file se na milayein. Codex P0-03 mein Test 7 ko JSON mode mein bhi chala kar generic stderr, khaali stdout aur exit 3 janche.

### P0S-04 · Minor · JSON misaal aur engine ke lafzon ka milaan

A2 31,33 mein `sha256` hai jabke [Source::algorithm()](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/catalogue.rs#L986-L992) `SHA-256` deta hai. A2 142 mein `MISSING` ki `reason` ki qeemat chhooti hai. Claude P0-02 ki mutawaqqa JSON files se pehle likhe ke naam jaisa mila waisa hi lena hai ya chhote harfon mein badalna hai, aur `MISSING` ki `reason` kya hogi. A2 67,134 ke mukhtasar ishare asal test mein poore objects se badlein. Yeh hash ki qeemat ka farq nahi hai.

## Source aur jaanch ki had

- Pehle SHA-256 se milaye hue [published 0.4.0 package](https://crates.io/crates/einvoice-validator/0.4.0) ke source `64e0440` ko dobara parh kar [FetchedRuleSet::manifest](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/catalogue.rs#L1103), [RuleSet::parse](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/manifest.rs#L343), [stylesheet version](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/manifest.rs#L84-L100), [StylesheetReport.sha256](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L156-L162), [normalize_space](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L574-L582) aur [dono renames](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L309-L317) milaye. In jagahon par Claude ka source se milaan durust hai.
- A2 ki dono JSON misaalein parse ho gayin. Pehli ke input numbers, chhupe raaste, summary, exit 4 aur pehli entry ki jaanch pack se mili. Archive, skeleton aur dono stylesheets ke chaar poore hashes [pins](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/pins/fetch-peppol.pins) se mile. CEN 1.3.16 aur Peppol 3.0.22 hain. Mukhtasar misaalein poora automated test nahi hain.
- Teen dafa milaan kiya. Pehle har jawab se docs, phir engine ki nakami se JSON aur tests, aakhir mein unit se ulta asal shart tak. Aakhri daur mein koi naya Blocker ya Important nahi mila. Scope sirf P0R-01–07 tha. Koi build, invoice validation, live rules download, Cargo ya CI test nahi chalaya.

## Owner ke liye khulasa

[Purane chhe sawal](claude-p0-gap-fixes-2026-12-14.md#owner-ke-sawal-meri-tajweez-ke-saath) aur [sawal 7](claude-p0-recheck-fixes-2026-12-14.md#owner-ke-sawal) **Pending** hain. In mein se kisi ka jawab P0-01 ke workspace ke liye alag se laazmi nahi mila. R 22 mein sawal 1 ka jawab P0-03 se pehle chahiye. Baqi faislon ko unke mutalliq kaam se pehle owner se milaya jaye.

**Agla qadam** — Claude P0S-01 mein seedhi engine ghalti aur adhoori report ka farq saaf kare. P0S-02 se 04 ko P0-02 se pehle durust kare. Codex badli hui shartein dobara milaye. Roadmap 8,19–20 ke mutabiq khula Blocker band hone aur owner ki alag `P0 Build Approved` ke baad hi coding shuru ho.
