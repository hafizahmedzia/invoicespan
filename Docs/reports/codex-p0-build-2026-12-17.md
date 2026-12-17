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

[0.0.22 · 96d19d7 · CI 50073442948](https://github.com/hafizahmedzia/invoicespan/actions/runs/50073442948) par checks, fetch-smoke, privacy aur conformance pass. Linux par unshare ke andar (a)–(c) bhi pass. Gitleaks saaf. Annotated tag aur development ke remote commit mile.

## P0-04 · 0.0.23

**Faisla.** Shipped pair ek martaba OnceLock mein parhte hain. Serde aur toml se dono files ki jaanch ke baad hi poora pack milta hai. **Kyun.** Adhoore map se ghalat fix dikh sakta hai. **Doosre options.** Har invoice par parse aur andaaze se BT nikalna rad kiye. **Badalna ho to** profile ke raaste, dono literal includes aur pinned release ka coverage saath jaanchein. Ghalat embedded data par mojooda panic guard hai. Claude ki files bilkul wahi hain.

| Jaanch | Kul | Chale | Pass | Chhore |
| --- | ---: | ---: | ---: | ---: |
| Rust, aam aur alag official run mila kar | 23 | 23 | 23 | 0 |
| Test 1 official | 678 | 581 | 581 | 97 (93 CreditNote, 4 Order) |
| Test 1 tawaqquaat | 590 | 590 | 590 | 0 |
| CLI contracts | 62 | 62 | 62 | 0 |
| Privacy aur disk | 70 | 70 | 70 | 0 |
| Test 5 offline fetch | 10 | 10 | 10 | 0 |
| Archive online aur ghalat local skeleton | 1 | 1 | 1 | 0 |
| Test 8 explanation JSON aur text ke jore | 5 | 5 | 5 | 0 |
| Test 8 loader ke test groups | 3 | 3 | 3 | 0 |
| Test 8 official aur compiled fatal IDs | 22 | 22 | 22 | 0 |
| Test 8 BT/BG links | 43 | 43 | 43 | 0 |
| Coverage ke ghalat cases | 7 | 7 | 7 | 0 |

Loader mein duplicate, metadata, field set, ID, date ki shakal, stylesheet naam, khaali, whitespace, control, non-ASCII, 80/200/200 ki hadein, dono keys aur BT/BG ki shakal aur duplicate jaanche. Coverage ne 1,144 official rules mein se in 22 ko syntax binding ya message, Schematron aur compiled XSLT se milaya. Nakli ID, warning, ghalat stylesheet, ghalat BT, copy, unmapped text aur missing compiled flag sab reject. Test 6 mein raw message JSON mein mask hua. Wazahat ka apna BT bilkul raha. Text mein bina wazahat ki warning par masking ke do mazeed checks hain. OrbStack par fmt, Clippy, test, deny, gitleaks, version aur fetch causes pass.

### Golden files

[Golden folder](../../cli/tests/golden) mein yeh tabdeeliyan hain.

| Files | Wajah |
| --- | --- |
| `fatal.json` | BR-CO-16 ki chaar BT, teen fields aur summary mein 1 |
| `values-masked.json` | Wahi wazahat aur BT, engine ka paigham ab bhi masked |
| `values-shown.json` | Wahi wazahat aur BT, ijazat wali terminal par asal farzi matn |
| `r001.json`, `r001.txt` | Naye. R001 ka BT-23 aur teen lines, saath R007 bina wazahat. Ginti 1/2 |
| `multi-bt.json`, `multi-bt.txt` | Naye. BR-CO-15 par BT-112, BT-109, BT-110 isi tarteeb mein |
| `empty-bt.json`, `empty-bt.txt` | Naye. R008 par wazahat hai aur BT list khaali |
| `warning.txt` | Nayi. UBL-CR-002 ki warning bina wazahat, exit 0. Pehle ki warning.json wahi |
| `xsd.txt` | Nayi. Schema ki null ID par koi wazahat nahin. Pehle ki xsd.json wahi |

Test 5 aur Break-It ka baqi saboot. Offline concurrent exits 0, 0. OrbStack mein khaali cache se online fetch aur ghalat local skeleton ka test bhi pass. macOS ke dono LLDB tests ke liye project ki alag copy mein CARGO_HOME se engine ka source liya. Purana build hilaane ki wajah se breakpoint resolve nahin hua. Debug symbols binary mein rakh kar naya Mac build banaya. Is par archive, skeleton, compile, staging, rename se pehle, darmiyan aur baad mein 7/7 recover hue. Pehle paanch INVALID, beech mein MISSING aur baad mein READY tha. Download calls 0, 0, 1 (3/3). Test 1 se 8 aur 17 Break-It rows ka local daur pass. Aakhri audit mein dobara ginti hogi.

[0.0.23 · c766e4f · CI 50075671789](https://github.com/hafizahmedzia/invoicespan/actions/runs/50075671789) par checks, fetch-smoke, conformance, privacy aur naya coverage pass. Annotated tag aur remote development ka commit mila.

## P0-05 · 0.0.24

**Faisla.** README aur CI misaal mein pehla poora wazahat wala published Git tag 0.0.23 pin kiya. **Kyun.** Pehle se maujood source ka saaf install aur nayi files ka imtehaan push se pehle ho saka. **Doosre options.** Badalti development branch ya abhi tak na bana tag. **Badalna ho to** dono commands mein naya tasdeeq shuda tag ek saath lagayein aur saaf install phir chalayein.

[24 farzi files](../../examples/invoices) apni core fixture se likhin. German seller, farzi contact, scheme 0088 ke check digit wale test numbers aur XX00TEST account. Koi official example nahin. Har file ke liye alag CLI exit, teen checks, har finding ki wazahat aur BT ki tarteeb TOML se milayi. Do saaf PASS, baqi 22 mein target FATAL. Folder mein 36 findings ki 30 wazahatein, exit 1. Saath aane wali IDs neeche hain. Baqi mein sirf target mila.

| Target | Saath |
| --- | --- |
| BR-CO-04 | BR-S-01, BR-S-08, UBL-SR-48 |
| BR-CO-10 | BR-CO-13 |
| BR-CO-13 | BR-CO-15 |
| BR-CO-14 | BR-CO-15 |
| BR-CO-15 | BR-CO-16 |
| BR-CO-17 | BR-CO-14, BR-S-09 |
| BR-S-02 | BR-CO-26 |
| DE-R-015 | PEPPOL-EN16931-R003 |
| DE-R-016 | BR-S-02, BR-CO-26 |
| PEPPOL-EN16931-R001 | PEPPOL-EN16931-R007 |

### README ka saaf OrbStack container

| Command | Exit | Nateeja |
| --- | ---: | --- |
| `cargo install --git https://github.com/hafizahmedzia/invoicespan --tag 0.0.23 --locked invoicespan` | 0 | Naya Rust 1.100.1 bookworm container, khaali Cargo home, c766e4f se ispan 0.0.23 |
| `ispan rules fetch peppol` | 0 | Naya cache, 3.0.22 ready |
| `ispan check examples/invoices/pass-de-to-de.xml --profile peppol` | 0 | PASS, koi finding nahin |
| `ispan check examples/invoices/pass-cross-border.xml --profile peppol --format json` | 0 | JSON mein 1 pass, 0 findings |
| `ispan check examples/invoices/fail-BR-CO-16.xml --profile peppol` | 1 | Mutawaqqa FAIL, BR-CO-16, chaar BT, why aur fix |

[Workflow](../../examples/github-actions.yml) mein read-only checkout SHA se pin hai. Pehli local jaanch mein setup aur fetch ke paigham JSON se pehle aa rahe the. Ab woh stderr par hain. Apna coverage job misaal ka wahi shell block chalata hai. Ghalat samples ke liye sirf exit 1 aur poori mutawaqqa JSON tasdeeq hoti hai. Misaal khud nonzero exit par fail hoti hai. Local folder ka test bhi pass.

Samples 24/24, README 5/5, mixed folder 1/1, CLI 62/62, privacy 70/70, Rust 23/23, official 581/678 ki 590/590 tawaqquaat (93 CreditNote, 4 Order daire se bahar), coverage 22/22 IDs, 43/43 links aur 7/7 nakami controls. Fmt, Clippy, deny, gitleaks aur versions pass. Panic executable ka naam parhne wale local helper ne pipe jaldi band ki thi. Poora Cargo output parh kar pipefail ke saath dobara verify kiya.

Offline fetch 10/10, dono concurrent exits 0, P0-03a ke teeno tests aur retries ke controls pass. Poora Break-It dobara P0-06 mein.
