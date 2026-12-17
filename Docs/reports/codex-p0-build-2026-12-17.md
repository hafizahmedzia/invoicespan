Document Status: In Use (2026-12-17)

# InvoiceSpan Phase 0 ki aakhri jaanch

## Merge aur do files ka milaap

- [0.0.20 · 8ffc56b](https://github.com/hafizahmedzia/invoicespan/actions/runs/50071769206) par Claude ka fast-forward aur annotated tag GitHub se mile. Push ke baad hi stash wapas lagaya.
- [0.0.21 · ea020c1](https://github.com/hafizahmedzia/invoicespan/actions/runs/50072208170) par [dono files ka poora diff](https://github.com/hafizahmedzia/invoicespan/compare/0.0.20...0.0.21) sirf 23 + 1 nayi lines hai. Handoff ke teen takraao hal kiye. Dono taraf ki har nayi line ka milaap jaancha. Pop mein takraao ki wajah se stash ki copy rakhi. Pehle se alag local tabdeeliyan is commit se bahar hain.
- Dono runs par checks, fetch-smoke, conformance aur privacy pass. Dono tags sirf docs ke hain. Rust version agli code unit mein barha.

## P0-03a · 0.0.22

[0.0.19 ka pehla attempt](https://github.com/hafizahmedzia/invoicespan/actions/runs/49516577086/attempts/1) GitHub se dekha. 10:16:21.275 se 10:16:55.321 UTC tak fetch, phir FETCH_FAILED aur exit 5. Doosre attempt ki chaar jobs pass. Engine 0.4.0 ke fetch/mod.rs mein paanch attempts ke darmiyan 2 + 4 + 8 + 16 second ka waqfa is waqt se milta hai. Purana adapter engine error gira deta tha. Koi HTTP number ya host saboot mein nahin. **Wajah pakki nahin hui, ab log mein dikhegi** (sirf mehfooz qism, aur agar milen to HTTP status aur pehchana host).

**Faisla.** CLI aur fetch-smoke ek hi qism istemal karte hain. Engine ke Io, Checksum aur Fetch se network, hash, cache ya source tay hota hai. Sirf network par wrapper 30 aur 60 second baad dobara chalata hai. **Kyun.** Hash ya cache ki nakami ko dobara koshish se chhupana nahin aur engine ka matn raasta dikha sakta hai. **Doosre options.** Har nakami par retry aur poora error chhapna dono rad. **Badalna ho to** engine ke naye version par classify_fetch ke format aur tests dobara milayein. JSON mein naya field nahin.

| Jaanch | Kul | Chale | Pass | Chhore |
| --- | ---: | ---: | ---: | ---: |
| (a) ghalat local hash, exit 5, aik koshish | 1 | 1 | 1 | 0 |
| (b) network band | 1 | 1 | 1 | 0 |
| (c) raaste aur XX00TEST ka ikhfa | 1 | 1 | 1 | 0 |
| Cache aur retry ke alag controls | 7 | 7 | 7 | 0 |
| Rust, official cases wale teen tests samet | 20 | 20 | 20 | 0 |
| Test 1 official | 678 | 581 | 581 | 97 (93 CreditNote, 4 Order P0 se bahar) |
| Test 1 tawaqquaat, do negative controls alag | 590 | 590 | 590 | 0 |
| CLI contracts | 57 | 57 | 57 | 0 |
| Privacy aur disk | 68 | 68 | 68 | 0 |

Dono negative controls ne ghalti pakri. False pass, false reject, ghalat darja aur adhoore 0. Break-It mein ghalat local hash aur masked naam jaanche. Tamam 17 rows ka alag hisaab P0-06 mein. Rustfmt, Clippy, cargo test, cargo deny aur version checks pass. Rust image ka download jaari tha, is liye Console rule 4 ke tehat alag Mac copy aur network band karne ke liye sandbox-exec. Python 3.9 mein tomllib nahin tha, maujooda 3.12 mein privacy pass. Purani sources copy ka hash nahin mila. Usay khole baghair verified archive aur skeleton ke dono digest milaye aur engine se jaanche. Yeh local file pehle CI attempt ki wajah ka saboot nahin.
