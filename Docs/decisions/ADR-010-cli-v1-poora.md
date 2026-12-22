Document Status: Locked (ADR; owner, 2026-12-22, neeche Status dekhein)

# ADR-010: CLI V1 Poora, Aur OpenPeppol Ke Jawab Ka Intezar Khatam

- **Date:** 2026-12-22
- **Status:** Accepted (owner, 2026-12-22). Owner ne yeh do faisle us Claude session mein diye jis ne CLI ka kaam shuru karwaya; alfaaz wahan se is session tak pohanche aur neeche waise hi likhe hain.
- **Badalta hai:** [ADR-008](ADR-008-cli-v1.md) V1-B (pehle V1 ka daaira) aur [ADR-005](ADR-005-p0-owner-faisle.md) F-06 (OpenPeppol ke jawab ka intezar). Baqi dono ADR waise hi.

## A: V1 Adhoora Nahin

- **Owner ke alfaaz:** "Isko yaar Poora bana Hai, ab Kisi ke intajaar nahin karna, kyonki mere paas abhi limit Hai, uske Baad mere paas limit nahin Hogi … refinement vagairah chalo Beshak Baad mein kar lenge review chalo hum codec se karva lenge".
- **Faisla:** jo teen cheezein ADR-008 V1-B ne baad ke liye rakhi thin, woh V1 mein wapas: **support report**, **EN16931 akela**, aur **CII** (XRechnung aur EN16931). In teen ke naam owner ne khud nahin ginaye; yeh us session ki tafseer hai, kyunke PRD ka V1 table inhi ko ginta tha.
- **CII ki shart qaim:** [product design](../prd/00-product-design.md#engine-ke-paimane) ke paanch paimane pehle, code baad mein. Poore na hon to CII `UNSUPPORTED` rahe aur wajah report mein. **Nateeja (2026-12-22):** paanchon poore, 17,443 files, ghalat PASS 0, ghalat reject 0 ([report](../reports/claude-engine-test-cii-2026-12-22.md)).
- **Ab bhi baad mein:** ZUGFeRD aur Factur-X PDF, SARIF, German, crates.io.
- **Badalna ho to:** teeno alag units hain (V1-11, V1-12, V1-13); koi ek hatana baqi do ko nahin chherta.

## B: Public Release OpenPeppol Ke Jawab Ka Intezar Nahin Karegi

- **Sawal aur jawab:** "OpenPeppol ke license jawab ke baghair public release karein?" Owner: "Haan, release karein". Poochte waqt bataya gaya tha ke hum OpenPeppol ki files nahin baant'te, user ka computer unhein official jagah se laata hai, aur kuch khatra baqi rehta hai.
- **Faisla:** F-06 ki "pehle jawab, phir pilot aur release" wali shart khatam.
- **Kya nahin badla:** OpenPeppol, CEN ya KoSIT ki koi rules file repo ya binary mein nahin ([ADR-003](ADR-003-v1-hadein.md)). OpenPeppol ne ijazat **nahin** di; un ka jawab aaya hi nahin. README yahi sach likhta hai.
- **Baqi khatra:** OpenPeppol baad mein aitraaz kare to `rules fetch peppol` band ya badalna par sakta hai. Us surat mein XRechnung aur EN16931 chalte rahenge: un ki files KoSIT se aati hain, Apache-2.0 aur EUPL-1.2 par.
- **Release khud:** push, tag, `production` aur GitHub Release par owner ki aakhri haan alag se, jab Codex jaanch chuka ho.

## Banane Ke Faisle (Claude, Docs Ke Mutabiq)

**Support report:** `ispan check … --support-report`, text ya JSON mein.
- Ginay hue fields hi nikalte hain: program, engine, profile, rules ke hash, verdict, rule ID, darja, BT, jagah, line, aur hamari wazahat ka unwan. Rule ka apna paigham nahin, kyunke us mein invoice ka tukra ho sakta hai. Report mein koi naya field aaye to support report mein khud nahin jata.
- Jagah sirf jaane pehchane element ke naam aur number: `/Invoice/cac:TaxTotal[1]`. Anjaane namespace ka element `*`.
- `--show-values` ke saath nahin chalti (exit 2).
- *Doosra option:* aaj ki masked JSON bhejna. Us mein rule ka paigham hota hai aur masking sirf pehchani hui values chhupati hai.

**EN16931 akela:** profile `en16931`, version `1.3.16` (CEN ke rules ka number).
- Rules KoSIT ki usi download se jo XRechnung laata hai, isi liye 1.3.16, 1.3.17 nahin. Hum us mein se sirf CEN ki file apne chhote manifest se load karte hain; hash KoSIT wale manifest ka. Engine ka naya patch nahin, naya download pata nahin.
- BT-24 mein kya likha hai, is par koi shart nahin: har Peppol ya XRechnung invoice EN 16931 invoice bhi hai. Is liye "EN16931 PASS" ka matlab "XRechnung PASS" nahin, aur report hamesha profile ka naam likhti hai. Darje CEN ke apne.
- *Doosra option:* engine ke andar rakhi CEN 1.3.17. Us se CEN ki file binary mein jati, jo ADR-003 mana karta hai.

**CII:** alag profile nahin; `--profile xrechnung` aur `--profile en16931` file ki qism dekh kar sahi rules chunte hain.
- CII ke element ke naam bilkul alag hain (`ram:DuePayableAmount`, `cbc:PayableAmount` nahin), is liye us ki wazahat aur BT map alag files mein: `rules-pack/explanations/cii/` aur `bt-map/cii/`. Un ka format wahi (`schema = 1`), is liye wazahat pages ka loader waise hi chalta hai.
- *Doosra option:* ek hi file mein dono ke fix. Purani files ka format badalta, aur ek fix galti se doosri qism par dikh sakta tha.

## Consequences

- Units V1-11 se V1-13, phir binaries aur aakhri jaanch dobara ([phase-01](../roadmap/phase-01-roadmap.md)).
- Nayi dependency nahin; JSON report ka `schema_version` `"1"` hi.
- Coverage ab EN16931 aur CII ke har fatal rule par bhi.
