Document Status: Locked (record, 2026-12-14). Yeh `einvoice-validator` main (2026-12-05) par tha, published 0.4.0 par nahin; published package ka saboot P0-02 `conformance` (P0G-06).

# Engine Test: einvoice-validator Bamuqabla Saxon-HE

- **Date:** 2026-12-14
- **Kis ne chalaya:** Claude (cloud machine, 4 CPU)
- **Maqsad:** [ADR-002](../decisions/ADR-002-engine-slot.md) ka 2–3 din wala test: kya `einvoice-validator` Peppol par official reference jaisa nateeja deta hai, aur kabhi ghalat PASS to nahin deta.
- **Scripts:** repo se bahar (owner ki project files mein `engine-test/`). Codex chahe to inhein `scripts/` mein laa sakta hai.

## Setup

| Cheez | Version |
| --- | --- |
| Engine | `einvoice-validator` 0.4.0 (main, commit 2026-12-05), Rust 1.99.1 se build |
| Reference | Saxon-HE 12.10 (Java 21), official Peppol Schematron par do alag compilers: ISO skeleton (ph-schematron 10.3.1) aur SchXslt 1.10.1 |
| Peppol 3.0.22 | GitHub tag 3.0.22 (commit 38d693d); `einvoice-validator` ne `rules fetch peppol` se khud banaya, archive ka SHA-256 us ke pin se mila |
| Peppol 3.1.0 | GitHub tag 3.1.0 (commit 35f81df) |

Peppol ka "hotfix" yahi 3.0.22 hai (release notes `v3.0.22-hotfix`, 2026-10-28; lazmi 2026-12-14). `einvoice-validator` isi par pinned hai.

## Nateeje

### Peppol 3.1.0 Bina Tabdeeli Load Nahin Hota

3.1.0 ki nai Luxembourg VAT check (rule `PEPPOL-COMMON-R058`) `format-integer()` use karti hai, jo XPath 3.0 ka function hai. Saxon chala leta hai. `einvoice-validator` saaf error deta hai (`XPST0017`) aur koi nateeja nahin deta: ghalat PASS nahin, lekin 3.1.0 abhi nahin chalta. Test ke liye sirf us ek line ko XPath 2.0 ke barabar expression se badla. Asal hal upstream mein yeh function jorna hai.

### Official Unit Tests (`unit-UBL-*`)

| Pack | Cases | Saxon se har finding (rule, flag, jagah) ek jaisi | Official expected nateeja | Ghalat PASS | Ghalat reject |
| --- | --- | --- | --- | --- | --- |
| 3.0.22 | 678 | 678 / 678 | 678 / 678 (Saxon bhi 678) | 0 | 0 |
| 3.1.0 (ek line ka patch) | 715 | 715 / 715 | 715 / 715 (Saxon bhi 715) | 0 | 0 |

SchXslt wale doosre reference se bhi rule ID aur flag har case mein mile; jagah (location) likhne ka tareeqa us compiler mein alag hai.

### Mutation Test (Ghalat PASS Ki Talaash)

Peppol ki examples (10 aur mulki) se har element ek ek kar ke hataya, aur raqam +0.01, date 2026-02-30 aur code "QQ" kiya: har pack 3,447 files.

| Pack | Files | Saxon se poori report ek jaisi | Saxon fatal | Ghalat PASS | Ghalat reject | Saxon crash |
| --- | --- | --- | --- | --- | --- | --- |
| 3.0.22 | 3,447 | 3,435 / 3,435 | 1,874 | 0 | 0 | 12 |
| 3.1.0 (patch) | 3,447 | 3,435 / 3,435 | 1,998 | 0 | 0 | 12 |

12 files (ghalat date) par Saxon beech mein ruk jata hai (`FORG0001`). In sab par `einvoice-validator` ne bhi wahi error diya aur invoice ko "invalid" kaha, "valid" nahin. Crash ko pass samjhne wala khatra ([KoSIT #214](https://github.com/itplr-kosit/validator/issues/214)) yahan nahin mila.

### Tezi Aur Memory (Median)

| Kaam | einvoice-validator | Saxon-HE |
| --- | --- | --- |
| Ek invoice, naya process (CEN + Peppol) | 0.115 s | 3.18 s |
| Ek invoice ki peak memory | 34 MB | 208 MB (ek stylesheet) |
| 3,447 files, 1 thread | 16.1 s (XSD check samet) | 26–29 s (sirf do stylesheets) |
| 3,447 files, 4 threads | 4.2 s | – |

## Jo Test Nahin Hua

- **XRechnung 3.0.2:** `Pending`. KoSIT ki files aur validator jar `projekte.kosit.org` se aate hain, aur yeh host test machine ke network se band tha (HTTP 403). Owner ki machine par ya host khulne par chalana hai.
- **EN16931 akela (CEN 1.3.17) aur CII:** `Pending`. Upar CEN sirf Peppol pack ke andar (UBL) chala.
- **UBL Credit Note:** Peppol unit tests mein alag ginti nahin ki; `Pending`.
- **Asal invoices:** nahin chalayi gayin (public repo, asal data nahin).

## Nateeja

Peppol 3.0.22 (UBL) par `einvoice-validator` ne 4,113 cases mein Saxon jaisa nateeja diya: ghalat PASS 0, ghalat reject 0. 3.1.0 ek missing function ki wajah se load nahin hota; function ki jagah ek line badal kar 4,150 cases mein bhi farq zero. Upstream [issue #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) owner ne 2026-12-14 ko post kiya.
