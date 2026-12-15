Document Status: In Use (2026-12-15)

# P0-04a: 22 Fatal Rules Ki Wazahat Aur BT Map (Pehla Round)

- **Likha:** Claude, 2026-12-15
- **Files:** `rules-pack/explanations/peppol-3.0.22.toml`, `rules-pack/bt-map/peppol-3.0.22.toml`
- **Format:** [02-data-model "Contract"](../architecture/02-data-model.md#contract-p0-04-loader-isi-par-2026-12-15) (isi commit mein pakka kiya)
- **Agla:** Codex ki [aakhri P0 brief](../briefs/codex-p0-final-2026-12-15.md) (P0-03a, P0-04, P0-05, P0-06)

## Khulasa

22 fatal rules chune: 18 engine test ke mutation run se jo sab se zyada aaye, aur 4 German domestic (`DE-R-*`) rules jo Germany se Germany ki har invoice par laagu hote hain. Har ID Peppol 3.0.22 ki official Schematron aur engine ki apni compiled XSLT mein `fatal` ke saath mili. Har BT ya to Peppol ki syntax binding us rule se jorti hai, ya rule ka apna message use naam se leta hai. Matn apni zaban mein hai, official matn copy nahin, aur fix sirf ishara hai.

## Rules Kaise Chune

1. **Mutation run dobara:** `ispan` 0.0.19 (`b309aad`) ko release build kar ke, Peppol 3.0.22 ki examples aur national examples se sirf **Invoice** files le kar engine test wala `mutate.py` chalaya (har element hatana, raqam +0.01, ghalat date, code `QQ`): **3,199 files**. Nateeja: 1,313 PASS, 1,874 FAIL, 12 INCOMPLETE (ghalat date wale, jaise engine test mein). 1,874 fatal wali files bilkul engine test ki ginti se milti hain. 133 alag fatal rule IDs aaye; 977 files mein schema error (rule ID `null`).
2. **Ginti ka tareeqa:** har rule ke liye kitni files mein woh kam az kam ek dafa fatal aaya.
3. **Chunao:** sab se zyada wale, lekin ek hi masle ke do roop (maslan BR-47/BR-48 jo VAT breakdown ke khaali hone par saath aate hain) ki jagah woh rules jo developer ko alag alag kaam batate hain. Routing ke bunyadi rules (`R001`, `R003`, `R010`, `R020`) kam ginti ke bawajood liye kyunke yeh asal Peppol rejections mein aam hain aur har invoice par laagu hote hain.
4. **German rules:** PRD ka pehla user German ERP/billing developer hai. Peppol 3.0.22 mein `DE-R-*` rules hain jo tab chalte hain jab seller aur buyer dono Germany mein hon. Mutation set mein koi DE se DE file nahin, is liye in ki ginti 0 thi. Claude ne base example se ek farzi DE se DE file banayi jo poori PASS hui, phir 4 copies mein ek ek cheez hatayi: har copy par target rule fatal aaya (saath mein sirf `R003` ya BR-S-02/BR-S-04 jaise mutalliq rules). Yeh file repo mein nahin (OpenPeppol example se bani, license `Pending`).

Yeh **pehla round aarzi** hai. Mutation ki ginti structure ke masle zyada dikhati hai (element hatana), asal duniya ki tarteeb nahin. Doosra round demand test hafta 1–2 ke asal masle se ([PRD](../prd/01-prd.md) section 4).

## 22 Rules

| # | Rule | Stylesheet | Mutation files | BT/BG | Title |
| --- | --- | --- | --- | --- | --- |
| 1 | `PEPPOL-EN16931-R008` | PEPPOL-EN16931-UBL | 362 | — | The invoice contains an empty element |
| 2 | `BR-06` | CEN-EN16931-UBL | 318 | BT-27 | Seller name (BT-27) is missing |
| 3 | `BR-S-08` | CEN-EN16931-UBL | 238 | BT-116, BT-119, BT-131 | Standard-rated VAT base (BT-116) does not match the lines |
| 4 | `BR-CO-04` | CEN-EN16931-UBL | 156 | BT-151 | Invoice line has no VAT category (BT-151) |
| 5 | `PEPPOL-EN16931-R120` | PEPPOL-EN16931-UBL | 124 | BT-131 | Line net amount (BT-131) does not match quantity and price |
| 6 | `BR-CO-15` | CEN-EN16931-UBL | 98 | BT-112, BT-109, BT-110 | Total with VAT (BT-112) is not total without VAT plus VAT |
| 7 | `BR-CO-10` | CEN-EN16931-UBL | 80 | BT-106, BT-131 | Sum of line net amounts (BT-106) is wrong |
| 8 | `BR-CO-17` | CEN-EN16931-UBL | 77 | BT-117, BT-116, BT-119 | VAT amount (BT-117) does not match taxable amount and rate |
| 9 | `BR-CO-14` | CEN-EN16931-UBL | 51 | BT-110, BT-117 | Total VAT (BT-110) is not the sum of the VAT breakdown |
| 10 | `BR-CO-16` | CEN-EN16931-UBL | 49 | BT-115, BT-112, BT-113, BT-114 | Amount due (BT-115) does not match the totals |
| 11 | `BR-CO-13` | CEN-EN16931-UBL | 44 | BT-109, BT-131, BT-107, BT-108 | Total without VAT (BT-109) does not match lines, allowances and charges |
| 12 | `BR-S-02` | CEN-EN16931-UBL | 34 | BT-31, BT-32, BT-63 | Standard-rated invoice has no seller VAT or tax ID (BT-31, BT-32, BT-63) |
| 13 | `BR-CL-14` | CEN-EN16931-UBL | 34 | BT-40, BT-55, BT-69, BT-80 | Country code is not a valid ISO 3166-1 code |
| 14 | `PEPPOL-EN16931-R051` | PEPPOL-EN16931-UBL | 24 | BT-5 | An amount uses a different currency than the invoice (BT-5) |
| 15 | `PEPPOL-EN16931-R001` | PEPPOL-EN16931-UBL | 12 | BT-23 | Business process (BT-23) is missing |
| 16 | `PEPPOL-EN16931-R003` | PEPPOL-EN16931-UBL | 10 | BT-10, BT-13 | Neither buyer reference (BT-10) nor order reference (BT-13) is given |
| 17 | `PEPPOL-EN16931-R010` | PEPPOL-EN16931-UBL | 12 | BT-49 | Buyer electronic address (BT-49) is missing |
| 18 | `PEPPOL-EN16931-R020` | PEPPOL-EN16931-UBL | 12 | BT-34 | Seller electronic address (BT-34) is missing |
| 19 | `DE-R-015` | PEPPOL-EN16931-UBL | DE se DE farzi file | BT-10 | German domestic invoice has no buyer reference (BT-10) |
| 20 | `DE-R-001` | PEPPOL-EN16931-UBL | DE se DE farzi file | BG-16 | German domestic invoice has no payment instructions (BG-16) |
| 21 | `DE-R-002` | PEPPOL-EN16931-UBL | DE se DE farzi file | BG-6 | German domestic invoice has no seller contact (BG-6) |
| 22 | `DE-R-016` | PEPPOL-EN16931-UBL | DE se DE farzi file | BT-31, BT-32, BG-11 | German domestic invoice has no seller VAT ID or tax number |

`why` aur `fix` ki poori lines file mein hain. Fix mein sirf element ka naam ya standard qeemat (maslan Peppol process ID `urn:fdc:peppol.eu:2017:poacc:billing:01:1.0`, jo syntax binding ki default qeemat hai); kisi invoice ki apni value kabhi nahin.

## BT Map Ka Qaida

- Har entry ya to Peppol 3.0.22 ki syntax binding (`structure/syntax/ubl-invoice.xml` aur `part/*.xml`) mein us element ka `BUSINESS_TERM` hai jis par `Reference type="RULE"` yahi rule hai, ya rule ka apna message use naam se leta hai. Apne andaze ka koi BT nahin. Is wajah se `R120` mein sirf `BT-131` hai (quantity aur price ke BT matn mein lafzon se samjhaye, map mein nahin).
- Pehli entry woh field jise rule jaanchta hai. `R008` (khaali element) ki list khaali hai kyunke woh kisi ek field ka nahin.
- `BG-n` bhi jaiz (maslan `DE-R-001` ka BG-16), contract mein likh diya.

## Tasdeeq

Claude ki script (`verify_explanations.py`, owner ki project files `invoicespan/p0-04a/` mein, repo se bahar) ne yeh sab jaancha, aur sab pass hua:

| Jaanch | Nateeja |
| --- | --- |
| Dono files TOML ke taur par parse, duplicate key nahin | ✅ |
| `schema`, `profile`, `version` dono files mein `profiles.toml` se mel | ✅ |
| Har entry mein bilkul paanch fields, koi khaali nahin, ek line, ASCII, had 80/200/200 | ✅ 22/22 |
| ID official 3.0.22 Schematron (1,144 IDs) mein, usi stylesheet mein, `fatal` | ✅ 22/22 |
| ID engine ki compiled XSLT (rules cache, 1,144 IDs) mein usi stylesheet aur `fatal` ke saath | ✅ 22/22 |
| Official message ka matn copy nahin | ✅ |
| Dono files ke keys ek | ✅ 22 |
| Har BT/BG binding ya message se, shakal sahi, duplicate nahin | ✅ |
| Matn mein likha har BT/BG map mein | ✅ |
| Mutation ya farzi DE file par har rule waqai aaya | ✅ 22/22 |

Script ki apni jaanch: 10 jaan boojh kar ghalat copies (nakli ID, duplicate ID, warning wali rule, ghalat stylesheet, ghalat BT, keys ka farq, ghalat profile, khaali `why`, anjaana field, copy kiya message): har ek par script fail hui. Codex ka CI `coverage` job yahi jaanchein karega (brief P0-04 step 5).

## Kaam Kaise Hua (record)

- Is machine se `github.com` ka archive download proxy ne roka (403), aur engine ka fetcher proxy use nahin karta. Is liye official repo tag `3.0.22` (`38d693d`) se `git archive … | gzip -cn` se archive banaya; us ka SHA-256 engine ke pin `0bec0d84…` se bilkul mila. Jar Maven Central se aaya. Phir `ispan rules fetch peppol --from-dir`, engine ne dono hash jaanch kar `ready` kiya.
- OpenPeppol ki koi file repo mein nahin aayi.

## CI Ki Ek Nakami (P0-03a ke liye)

`0.0.19` ke run [49516577086](https://github.com/hafizahmedzia/invoicespan/actions/runs/49516577086) ke pehle attempt mein `conformance` ka `ispan rules fetch peppol` 10:16:21 se 10:16:55 (34 s) ke baad `FETCH_FAILED` 5 par ruka. Engine har file ki 5 koshishein 2, 4, 8, 16 s ruk kar karta hai (60 s timeout), is liye andaza hai ke koshishein jaldi nakam huin (HTTP 429/5xx ya connection reset). Asal wajah nahin dikhti kyunke `core/src/engine/einvoice.rs` ka `fetch_rules` engine ki ghalti phenk deta hai. Hal brief ke P0-03a mein.

## Docs Jo Isi Commit Mein Badle

- `02-data-model`: wazahat aur BT map ka contract (do tables), jorne aur load fail ka qaida, `stylesheet` field, `BG-n`, R001 ki misaal.
- `05-ui-design-system`: BT list comma se, R001 ki fix line.
- `01-system-architecture`: `coverage` job ki tafseel.
- Roadmap: P0-03a aur P0-06 nayi units, P0-04/05 ki acceptance, Test 8 ki poori list, P0-04a pehla round ho chuka.
- `status.md`, `handoff.md`.

## Owner Ke Liye

Koi naya faisla nahin chahiye. Ek tajweez: doosre round mein (demand test hafta 1–2 ke baad) asal invoices ke masle dekh kar list badlegi; tab tak yeh 22 aarzi hain.
