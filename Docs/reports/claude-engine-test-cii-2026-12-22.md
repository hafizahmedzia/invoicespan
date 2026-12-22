Document Status: Locked (record, 2026-12-22)

# Engine Test 3: CII (XRechnung Aur EN16931)

- **Date:** 2026-12-22
- **Kis ne chalaya:** Claude, owner ke Mac par OrbStack containers mein (network band; sirf official files ka download alag).
- **CII kya hai:** UN/CEFACT ka XML format (Cross Industry Invoice, D16B). Wahi invoice, UBL se alag element naam; ZUGFeRD aur Factur-X ke andar bhi yahi XML hota hai.
- **Maqsad:** [ADR-010](../decisions/ADR-010-cli-v1-poora.md) ki shart: CII tabhi V1 mein aaye jab engine [paanchon paimane](../prd/00-product-design.md#engine-ke-paimane) poore kare. [Test 2](claude-engine-test-v1-2026-12-22.md) mein CII nahin tha.

## Nateeja

| Profile | Files | Ghalat PASS | Ghalat reject | Paimane |
| --- | --- | --- | --- | --- |
| EN16931 CII, CEN 1.3.16 | 8,494 | 0 | 0 | Poore |
| XRechnung 3.0.2 CII | 8,949 | 0 | 0 | Poore, UBL wali sharton ke saath (scenario hum khud dekhte hain, `fail_closed` band) |

Kul 17,443. Koi file chhori nahin gayi. **Faisla: CII V1 mein ban sakta hai (V1-13).**

## Reference Aur Files

| Cheez | Version |
| --- | --- |
| Engine | `einvoice-validator` 0.4.0, repo ki `vendor/` wali copy (Peppol 3.1.0 ke patch samet; patch CII ke raaste ko nahin chhoota) |
| Reference 1 | Saxon-HE 12.10 (Java 21) official stylesheets par; CII D16B XSD ki jaanch Java ke apne validator se |
| Reference 2 (XRechnung) | KoSIT validator 1.6.3, configuration 2026-08-31 |
| Rules | `EN16931-CII` 1.3.16 aur `XRechnung-CII` (Schematron 2.6.0), dono KoSIT ke us package se jo `ispan rules fetch xrechnung` laata hai |
| XRechnung ke official mutants | XML Mutate 0.6 se 635; fehrist ka SHA-256 `3175760746792080f6952e6303bd5ac2fec2183dfe906174e454254d68de51ce` = engine ka apna pin |

Hamare mutants test 2 ke tareeqe se: official examples se har element ek ek kar ke hataya, dohraya, khaali kiya; raqam, tareekh aur codes bigare.

## Tafseel

### EN16931 CII (Saxon se)

| Test | Files | Sahi / radd | Findings bilkul ek jaisi | Baqi |
| --- | --- | --- | --- | --- |
| CEN ke unit tests | 9 | – / 9 | 9 | CEN ki tawaqqo 9 / 9 |
| CEN examples, KoSIT testsuite, Schematron tests | 184 | 148 / 36 | 184 | – |
| Hamare mutants | 8,301 | 2,145 / 6,156 | 8,047 | 234 par engine ne report ke bajaye ghalti di, Saxon bhi wahin ruka; 20 kharab XML dono ne radd ki |

### XRechnung CII (KoSIT se, aur jagah Saxon se)

| Test | Files | KoSIT sahi / radd | Rule aur darja ek jaise | Baqi |
| --- | --- | --- | --- | --- |
| CEN examples, KoSIT testsuite, Schematron tests | 184 | 118 / 66 | 181 | 3 bina scenario, dono par |
| Official mutants | 635 | 203 / 432 | 617 | 13 XSD ki ghalti dono par; 5 kharab XML dono ne radd ki |
| Hamare mutants | 8,130 | 1,272 / 6,858 | 5,168 | 2,584 XSD ki ghalti dono par; 65 bina scenario dono par; 313 par rule beech mein ruka |

- **Saxon ka 12 files par farq asal farq nahin:** un par aam "EN16931 (CII)" scenario lagta hai, jis mein XRechnung ke rules chalte hi nahin; reference ne woh rules phir bhi chala diye the. KoSIT se in par bhi farq 0.
- **"Rule beech mein ruka":** CII ka XSD bohot se elements dohrane deta hai, aur CEN ke rules wahan ek hi ki tawaqqo rakhte hain. Tab Saxon bhi ghalti par rukta hai. EN16931 mutants mein yeh 1,370 files par hua (UBL ke 7,207 mein 29). Hamara jawab `INCOMPLETE` (exit 3), kabhi `PASS` nahin. Asal invoices mein yeh UBL se zyada dikh sakta hai.

## Code Ke Liye Baatein

1. **CII ke apne scenarios:** "EN16931 XRechnung (CII)", "… Extension (CII)", "… CVD (CII)". Aam "EN16931 (CII)" XRechnung nahin; UBL jaisa hi jaal.
2. **Paanch CEN warnings ko XRechnung error banata hai:** `CII-SR-452`, `-453`, `-454`, `-465`, `-466`. In ki wazahat bhi chahiye.
3. **Wazahat UBL se nahin li ja sakti:** CII ke 401 lazmi rules (akele EN16931 mein 335) mein se 280 ke ID UBL jaise hain, 121 sirf CII ke; fix ke element sab mein alag. Chand rules ka matlab bhi alag hai (maslan `BR-51`, `BR-53`).
4. **Masking:** naam, pata, IBAN aur tax ID ke CII element alag hain; `mask.rs` mein alag fehrist chahiye, warna values nikal sakti hain.

## Kaise Dobara Chalayein

Scripts repo se bahar (`~/Documents/Claude/invoicespan-engine-test-2026-12-22/scripts/`: `cii_prep.py`, `cii_all.sh`, `cii_compare.py`). Repo ke andar mustaqil jaanch `scripts/v1_xrechnung.py` mein, CI ki `xrechnung` job.
