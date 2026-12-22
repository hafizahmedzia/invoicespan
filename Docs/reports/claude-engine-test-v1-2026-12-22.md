Document Status: Locked (record, 2026-12-22)

# Engine Test 2: Credit Note, XRechnung, EN16931 Aur Peppol 3.1.0

- **Date:** 2026-12-22
- **Kis ne chalaya:** Claude, owner ke Mac par OrbStack containers mein (network band; sirf official files ka download alag).
- **Maqsad:** [CLI V1](../roadmap/phase-01-roadmap.md) mein kaunsa profile [engine ke paimane](../prd/00-product-design.md#engine-ke-paimane) poore karta hai. [Pehla test](engine-test-2026-12-14.md) in chaar par `Pending` tha.
- **Farq:** pehla test engine ke `main` par tha; yeh **published** `einvoice-validator` 0.4.0 (crates.io) par.

## Nateeja

| Profile | Files | Ghalat PASS | Ghalat reject | Paimane |
| --- | --- | --- | --- | --- |
| Peppol 3.0.22 UBL Credit Note | 4,261 | 0 | 0 | Poore |
| Peppol 3.0.22 UBL Invoice (dobara, control) | 2,294 | 0 | 0 | Poore |
| XRechnung 3.0.2 UBL (Invoice 5,936, Credit Note 2,377) | 8,313 | 0 | 0 | Poore, do sharton ke saath (neeche) |
| EN16931 UBL akela, CEN 1.3.17 (Invoice 6,165, Credit Note 2,264) | 8,429 | 0 | 0 | Poore; ship karne ka raasta alag sawal |
| Peppol 3.1.0 UBL (Invoice 7,788, Credit Note 4,262) | 12,050 | 0 | 0 | Published engine load nahin karta. Chhote patch ke saath poore |

Kul 35,347 files. Har file par jahan engine ne report di, us ki har finding (rule ID, flag, jagah) reference se bilkul ek jaisi thi.

## Reference Aur Files

| Cheez | Version |
| --- | --- |
| Engine | `einvoice-validator` 0.4.0, crates.io SHA-256 `36c8aa69…cab0` (= `Cargo.lock`), Rust 1.100.1 |
| Reference 1 | Saxon-HE 12.10 (Java 21) official stylesheets par; UBL 2.1 XSD ki jaanch Java ke apne validator se |
| Reference 2 (XRechnung) | KoSIT validator 1.6.3, configuration 2026-08-31 (SHA-256 `2530cd10…21a8`) |
| Peppol 3.0.22 | commit `38d693d`; hamari compile ki hui stylesheets ke hash engine ke pins se mile (`06a850a4…`, `8c318aad…`) |
| Peppol 3.1.0 | commit `35f81df`, archive SHA-256 `a47bb325…3d2f`, CEN 1.3.17. Reference asal, bina badli files par |
| CEN | 1.3.17, stylesheet SHA-256 `fc4e6cfa…ca7c` (engine wali hi) |
| XRechnung | 3.0.2, Schematron 2.6.0, CEN 1.3.16; testsuite 2026-08-31; official mutants XML Mutate 0.6 se (fehrist ka SHA-256 `93bc09b0…ca61` = engine ka pin) |

Hamare mutants: official examples se har element ek ek kar ke hataya, dohraya, khaali kiya; raqam +0.01; date `2026-02-30`; codes aur `currencyID`/`unitCode`/`schemeID` par `QQ`.

## Tafseel

| Test | Files | Findings bilkul ek jaisi | Rule beech mein ruka (dono par) | Official tawaqqo |
| --- | --- | --- | --- | --- |
| Peppol 3.0.22 unit | 674 (581 Invoice, 93 Credit Note) | 674 | 0 | 683 / 683 |
| Peppol 3.0.22 examples | 75 | 75 | 0 | – |
| Peppol 3.0.22 Credit Note mutants | 4,159 | 4,136 | 23 | – |
| Peppol 3.0.22 Invoice mutants | 1,647 | 1,640 | 7 | – |
| CEN 1.3.17 unit | 1,131 (915, 216) | 1,131 | 0 | 1,133 / 1,133 |
| CEN examples | 91 | 91 | 0 | – |
| CEN mutants | 7,207 | 7,176 | 29 (aur 2 kharab XML, dono ne radd kiye) | – |
| Peppol 3.1.0 unit | 711 (617, 94) | 711 | 0 | 762 / 762 |
| Peppol 3.1.0 examples | 75 | 75 | 0 | – |
| Peppol 3.1.0 Credit Note mutants | 4,159 | 4,136 | 23 | – |
| Peppol 3.1.0 Invoice mutants | 6,529 | 6,504 | 25 | – |
| Peppol 3.1.0 Luxembourg VAT (`R058`) | 576 | 576 | 0 | – |
| XRechnung testsuite, examples, unit bases | 298 | 286 (aur 12 bina scenario) | 0 | – |
| XRechnung official mutants | 1,119 | 1,101 (aur 2 bina scenario, 16 kharab XML) | 0 | – |
| XRechnung hamare mutants | 6,896 | 6,825 (aur 36 bina scenario) | 35 | – |

- **Chhore hue:** har Peppol version ke 4 `Order` cases (invoice nahin). Koi aur case nahin chhora.
- **"Rule beech mein ruka":** zyada tar `PartyLegalEntity` do dafa hone par. Saxon bhi wahin rukta hai. Engine yahan ghalti deta hai, "valid" nahin; hamara nateeja `INCOMPLETE` (exit 3), kabhi PASS nahin.
- **XRechnung ka darja:** jin files mein XSD ghalti nahin, un mein har rule ka darja KoSIT ke apne qaide (`customLevel`) se mila.
- **Raftaar:** ek invoice, naya process, container mein: Peppol 3.0.22 34 ms, 3.1.0 35 ms, XRechnung 30 ms, EN16931 25 ms.

## Kya Naya Pata Chala

1. **XRechnung mein "aam EN16931" bhi pass ho jata hai.** KoSIT ki configuration mein 7 UBL scenarios hain: 5 XRechnung ke aur 2 aam EN16931 ke. Jis invoice par sirf `urn:cen.eu:en16931:2017` likha ho us par XRechnung ke rules chalte hi nahin, phir bhi jawab "valid" hai (test mein 15 files). `--profile xrechnung` mein hamein scenario khud dekhna hoga, warna jhoota "XRechnung PASS" milega.
2. **Hamara maujooda `fail_closed(true)` XRechnung par ghalat reject deta hai.** 298 files mein se 52 sahi invoices radd huin, kyunke XRechnung ke `information` darje ko woh fatal bana deta hai. XRechnung ke liye `fail_closed(false)` aur anjaane flag ki apni jaanch chahiye. Peppol par maujooda tareeqa theek hai.
3. **XRechnung mein kisi scenario ka na milna** (14 test files aur 36 mutants) KoSIT ke haan radd hai. Hamara maujooda code ise `INCOMPLETE` kehta.
4. **Peppol 3.1.0 mein do cheezein kam hain, ek nahin:** (a) `format-integer()` function, (b) engine ki fehrist mein sirf 3.0.22 ka pata aur hash hai. Upstream sirf function jore to bhi 3.1.0 fetch nahin hoga, aur `--compare` ko dono versions ek saath chahiye.
5. **EN16931 akela** engine mein CEN ki stylesheet binary ke andar rakh kar chalta hai (EUPL-1.2). Yeh hamare qaide "bahar ke rules binary mein nahin" ([ADR-003](../decisions/ADR-003-v1-hadein.md)) se takrata hai.

## Peppol 3.1.0: Do Raaste Aazmaye

| Raasta | Kya badla | Nateeja |
| --- | --- | --- |
| A. Engine mein chhota patch | `einvoice-xpath-eval` mein `format-integer` (sirf `0`, `00` jaisi shakal), `einvoice-validator` mein 3.1.0 ki pins aur fehrist ki entry; pins ki file samet taqreeban 80 lines | Asal 3.1.0 files bina badle chalti hain; 3.0.22 aur 3.1.0 ek hi cache mein asal download se saath chale |
| B. Rule ki ek line badalna | Schematron ki line 265 XPath 2.0 mein | Nateeje A jaise, byte ba byte. Magar official file badalni parti hai aur download ka intezam alag |

A repo ki ek alag copy mein bhi aazmaya (engine ke do crates `vendor/` mein, CEN ki files nikaal kar): `cargo fmt --check`, `clippy -D warnings`, workspace ke tests aur `cargo deny check` pass; `cargo install --git` se bhi `ispan` bana aur chala. Asal branch mein koi code nahin badla.

## Lazmi Rules Ki Ginti

| Profile | Fatal rules | Wazahat abhi |
| --- | --- | --- |
| Peppol 3.0.22 | 420 (CEN 281, Peppol 139) | 22 |
| Peppol 3.1.0 | 548 (CEN 284, Peppol 264) | – |
| XRechnung 3.0.2 | 347 (CEN 281, XRechnung stylesheet 66) | – |
| Teeno mila kar, alag IDs | 615 | 22 |

3.0.22 se 3.1.0: 149 naye fatal, 21 khatam (Canary Islands ke `BR-AF-*`, `BR-AG-*` ab `BR-IG-*`, `BR-IP-*`; aur `GR-R-001-5`), 399 mushtarak jin mein 16 ki shart badli.

## Jo Test Nahin Hua

- CII (XRechnung ya EN16931), ZUGFeRD PDF: V1 lean mein nahin.
- Asal invoices: nahin (public repo, asal data nahin).
- macOS aur Windows par engine: sirf Linux (arm64) container. Binaries wale unit mein.
- Memory: nahin napi.

## Files Kahan

Scripts, patch ki `.diff` aur nateeje: `~/Documents/Claude/invoicespan-engine-test-2026-12-22/` (repo se bahar). Official files commit nahin huin.

## Disk Ka Hisab

- **Bana:** test folder 2.2 GB, OrbStack volumes `invoicespan-cache-cli-target` (3.9 GB) aur `invoicespan-cache-cli-registry` (0.3 GB), images `eclipse-temurin` (709 MB) aur `gitleaks` (79 MB).
- **Hataya:** dono volumes, dono images, aur dobara ban sakne wali test files (1.9 GB).
- **Rakha (taqreeban 260 MB):** scripts, patch, official files aur nateeje, Codex ki jaanch aur aage ke conformance ke liye.
