Document Status: In Use (2026-12-22). Naya engine, naye rules ya naya platform aaye to yahan ki ginti dobara.

# Jaanch Ka Saboot

InvoiceSpan ke daawe kin files par, kis reference ke saamne aur kab jaanche gaye. Yeh koi certification nahin: InvoiceSpan official validator nahin, balke us se milaya hua tool hai.

**Reference:** wohi files do aur programs se bhi guzrin, Saxon-HE 12.10 (official stylesheets chalane wala program) aur KoSIT validator 1.6.3 (XRechnung ka official validator). Nateeja tab sahi gina gaya jab dono taraf ek ho.

## Engine Ke Test

Date 2026-12-22, `einvoice-validator` 0.4.0, Rust 1.100.1, Linux arm64 container, net band. Peppol 3.1.0 hamare chhote patch ([vendor](../../vendor/README.md)) ke saath. Pehla test 2026-12-14 ko engine ke `main` par sirf Peppol 3.0.22 Invoice ka tha.

| Profile | Files | Ghalat PASS | Ghalat reject |
| --- | --- | --- | --- |
| Peppol 3.0.22 UBL (Invoice 2,294, Credit Note 4,261) | 6,555 | 0 | 0 |
| Peppol 3.1.0 UBL | 12,050 | 0 | 0 |
| XRechnung 3.0.2 UBL | 8,313 | 0 | 0 |
| EN16931 UBL, CEN 1.3.17 | 8,429 | 0 | 0 |
| XRechnung 3.0.2 CII | 8,949 | 0 | 0 |
| EN16931 CII, CEN 1.3.16 | 8,494 | 0 | 0 |

- **Files kahan se:** publishers ke unit tests, misaalein aur official mutants (jaan boojh kar bigaari hui files), aur hamare mutants: har element hataya, dohraya, khaali kiya; raqam, tareekh aur codes bigaare.
- **Raftaar:** ek chhoti invoice, naya process: 25 se 35 ms.
- Yeh bari ginti isi tareekh aur isi engine ki hai. Mutants banane wale scripts is repo mein nahin; neeche wali jaanch har koi dobara chala sakta hai.

## Har Badlao Par (CI)

| Jaanch | Cases | Script |
| --- | --- | --- |
| Peppol 3.0.22 ke official unit tests | 674 (581 Invoice, 93 Credit Note), 683 tawaqqo | `cargo test -p invoicespan-core -- --include-ignored` |
| Peppol 3.1.0 ke official unit tests | 711 (617 Invoice, 94 Credit Note), 762 tawaqqo | wahi |
| KoSIT se muqabla, XRechnung | 2,216 | `scripts/v1_xrechnung.py` |
| KoSIT se muqabla, EN16931 | 3,356; in mein CEN ke 1,140 unit tests, 1,142 tawaqqo | wahi |
| Har fatal rule ki wazahat | 2,333 | `scripts/p0_coverage.py` |
| Fix ke qadam chala kar, aur site ki aath misaalein (UBL aur CII) | 23 + 16 | `scripts/v1_fixes.py` |
| Privacy: disk, terminal, panic, support report | – | `scripts/p0_privacy.py`, `scripts/v1_support.py` |

Files aur un ke SHA-256 `versions.lock.json` ke `test_sources` mein; Peppol ke commits usi ke `peppol` mein. Poori commands [ci.yml](../../.github/workflows/ci.yml) mein.

## Hudood

- **Chhore hue:** har Peppol version ke 4 `Order` cases; woh invoice nahin.
- **Adhoori jaanch:** kuch bigri hui files par rule beech mein ruk jata hai, Saxon mein bhi. Jawab `INCOMPLETE` (exit 3) hai, `PASS` kabhi nahin. CII mein yeh zyada hota hai, kyunke us ka schema bohot se elements dohrane deta hai.
- **KoSIT se farq:** jahan file schema par hi radd hoti hai wahan rules ki poori list nahin milayi jati, sirf nateeja. CEN ke 1,140 unit tests aise tukre hain, poori invoices nahin.
- **28 wazahatein un rules ki hain jo kabhi fail nahin hote:** `BR-CO-05` se `BR-CO-08` (chhe packs) aur CII ke `BR-AF-09`, `BR-AG-09`. Publisher ne in ki shart hamesha sach rakhi hai. Un par `active = false` likha hai aur site unhein mashwara kehti hai; jaanch ki ginti mein inhein asar wala mat gino.
- **Wazahat ka matn** machine se itna hi jaancha jata hai: rule maujood, field aur element sahi, "bilkul ek" wale rules mein dohrana bhi zikr, aur 23 namoonon par fix chala kar. Baqi matn insaan ya doosre reviewer ne parha hai.
- **Nahin jaancha:** asal customer invoices (public repo, jaan boojh kar), ZUGFeRD aur Factur-X PDF, memory ka kharch.
- **`BR-CO-15` CII mein narm hai:** official shart us file ko bhi guzar deti hai jis mein VAT ke sath total bilkul VAT ke baghair wale total ke barabar ho. `ispan` aur KoSIT dono us par `PASS` dete hain.
- **Bohat zyada ghaltiyan:** aam bari invoice ka waqt lines ke hisaab se barhta hai (4,000 lines, 0.6 second). Ek hi qism ki hazaron ghaltiyan hon to engine har ghalti ki jagah alag ginta hai: 1,000 lines par 0.4, 4,000 lines (8,000 ghaltiyan) par 4.7 second, `--compare` par dugna. Report chhapne ka waqt is mein na hone ke barabar hai (2026-12-22, release build).
- **License:** OpenPeppol, CEN aur KoSIT ke rules is repo ya binary mein nahin. OpenPeppol se ijazat maangi, jawab `Pending`.
