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

[0.0.24 · 1671553 · CI 50077046819](https://github.com/hafizahmedzia/invoicespan/actions/runs/50077046819) par checks, fetch-smoke, conformance, privacy aur coverage pass. Misaal mein usi shell block ka nateeja jaancha. GitHub par annotated tag aur development dono mile.

## P0-06 · 0.0.25

**Faisla.** Jo baat CLI mein saaf tay thi us ka code aur test saath theek kiya. Jahan docs aapas mein mukhtalif hain wahan Claude ke liye line likhi. **Kyun.** JSON padhne wale aur terminal par chalane wale dono ko agla qadam milna chahiye. **Doosre options.** Naya JSON field ya text mein ek hi hint do baar. **Badalna ho to** Problem ka message, text aur dono golden ek saath jaanchein. CLI ka exit aur JSON ki shakal wahi hain.

### Tests 1–8

Neeche aik poore daur ki ginti hai. Local aur GitHub par yahi cases hain. Ginti har row ki apni ikai mein hai. Ek test kai shartein jaanchta hai, is liye rows ko jama na karein. GitHub ka nateeja neeche alag hai.

| Test aur ikai | Kul | Chale | Pass | Chhore | Saboot |
| --- | ---: | ---: | ---: | ---: | --- |
| 1 official cases | 678 | 581 | 581 | 97 | 93 CreditNote, 4 Order P0 mein nahin. Invoice ka koi case nahin chhora |
| 1 tawaqquaat | 590 | 590 | 590 | 0 | Ghalat pass, reject, darja aur adhoora 0. Stylesheet hatane aur darja badalne ke 2/2 controls pakre |
| 2 poori file ki shartein | 10 | 10 | 10 | 0 | PASS, FAIL, warning, XSD, XSD+D7, Internal, NotXml, null ID, null location, R001 success ke saath FAIL |
| 3 contract ki rows | 31 | 31 | 31 | 0 | 04 ki 10 run, 12 document aur 9 misaalein. D6 ke dono input errors bhi chale |
| 3 exit ki tarteeb | 12 | 12 | 12 | 0 | Exit 0–5 dono tarteebon mein. R4 terminal matrix Test 6 mein |
| 4 alag JSON golden | 35 | 35 | 35 | 0 | CLI, core aur privacy. Summary dobara gini. R1 ke 4 khaali stdout aur panic alag. OS kill par JSON laagu nahin |
| 5 rules aur fetch | 23 | 23 | 23 | 0 | 10 offline, 1 online, 7 interruption, 5 check (cache root nahin, missing, corrupt, engine aur release mismatch) |
| 5 download calls ke controls | 3 | 3 | 3 | 0 | 0, 0, 1. Sirf archive online aaya. Ghalat local skeleton ka download 0 |
| 6a masking | 9 | 9 | 9 | 0 | 3 Rust tests aur 6 naam wale inputs text aur JSON mein |
| 6b privacy aur disk | 78 | 78 | 78 | 0 | 18 mel × 2 formats, precedence, values, naam, panic, rang. Temp aur cache mein jaan boojh kar tabdeeli ke 2/2 controls bhi pakre |
| 7 panic | 2 | 2 | 2 | 0 | Text aur JSON mein alag process, exit 3, khaali stdout, generic stderr |
| 8 text aur JSON ke jore | 5 | 5 | 5 | 0 | R001 + R007, warning, kai BT, khaali BT, null ID |
| 8 loader test groups | 3 | 3 | 3 | 0 | Asal pack, dono taraf keys aur metadata, har field aur had. Tafseel P0-04 mein |
| 8 fatal IDs | 22 | 22 | 22 | 0 | 1,144 official rules, pinned stylesheet aur compiled XSLT |
| 8 BT/BG links | 43 | 43 | 43 | 0 | Binding ya rule message aur matn ka map se milaan |
| 8 jaan boojh kar ghalat cases | 7 | 7 | 7 | 0 | Sab reject hue |
| 8 farzi samples | 24 | 24 | 24 | 0 | 2 saaf, 22 mein target FATAL, wazahat aur BT |

[CLI](../../scripts/p0_contracts.py) 79/79, [privacy](../../scripts/p0_privacy.py) 78/78, [Rust](../../core/tests/conformance.rs) 23/23 (alag verified cache wale run samet). [Fetch causes](../../scripts/p0_fetch_cause.py) a, b, c aur cache, 6 retry controls pass. [Coverage](../../scripts/p0_coverage.py) aur [samples](../../scripts/p0_samples.py) pass. Version, fmt, Clippy, test, deny aur gitleaks saaf. Local OrbStack mein network band kar ke bhi jaancha. Debugger LLDB ke liye Mac par alag build. Khaali cache mein online fetch ke baad engine ne downloads hata diye (fetch/mod.rs:274). Isi liye CI tests ke liye alag aarzi folder mein dono sources ka SHA-256 dobara milta hai. Dono digest local verified, naye process mein offline load pass.

### Break-It

| # | Koshish aur nateeja | Kul | Chale | Pass | Chhore |
| ---: | --- | ---: | ---: | ---: | ---: |
| 1 | 20 MiB aur +1, file aur stdin. 0 aur TOO_LARGE 2 | 4 | 4 | 4 | 0 |
| 2 | UTF-8 BOM, pass | 1 | 1 | 1 | 0 |
| 3 | UTF-16, ISO declaration, ghalat bytes. UNSUPPORTED_ENCODING 2 | 3 | 3 | 3 | 0 |
| 4 | DOCTYPE, XXE, entity. DOCTYPE_NOT_ALLOWED 2 | 3 | 3 | 3 | 0 |
| 5 | Depth 256 engine tak, 257 aur 300 TOO_DEEP 2 | 3 | 3 | 3 | 0 |
| 6 | Folder mein link aur loop dono chhore, hang nahin | 2 | 2 | 2 | 0 |
| 7 | Seedha symlink follow hua | 1 | 1 | 1 | 0 |
| 8 | Beech mein file gayi. PASS, READ_FAILED, PASS | 1 | 1 | 1 | 0 |
| 9 | Khaali folder akela aur file ke saath. EMPTY_INPUT 2 | 2 | 2 | 2 | 0 |
| 10 | Na parhne wala folder. READ_FAILED | 1 | 1 | 1 | 0 |
| 11 | Do stdin. BAD_ARGUMENT 2 | 1 | 1 | 1 | 0 |
| 12 | CreditNote, CII, namespace, root. NOT_SUPPORTED 4 | 4 | 4 | 4 | 0 |
| 13 | Peppol 3.1.0, XRechnung, xyz, profile ghayab. 4, 4, 2, 2 | 4 | 4 | 4 | 0 |
| 14 | Corrupt hash, engine aur release mismatch. Exit 5 | 3 | 3 | 3 | 0 |
| 15 | Local archive, local skeleton, online archive phir local skeleton. Hash par exit 5 | 3 | 3 | 3 | 0 |
| 16 | Install ko 7 jagah roka. 5 INVALID, renames ke beech MISSING, aakhir READY. Sab dobara READY | 7 | 7 | 7 | 0 |
| 17 | XX00TEST naam aur kharab XML. Sirf #1, NOT_XML 2 | 1 | 1 | 1 | 0 |

Rows 1–14 aur 17 ke liye CLI, core aur privacy tests. Rows 15–16 ke liye [offline](../../scripts/p0_fetch.py), [online](../../scripts/p0_network.py), [download ginti](../../scripts/p0_download_counts.py) aur [interruption](../../scripts/p0_interrupt.py). Dono concurrent fetch ka local exit 0 tha. Dashboard ke liye aik row ko aik martaba gina, 17/17. Koi row haath se pass nahin ki.

### Findings

Jaanch ki bunyaad tag 0.0.24 hai. Architecture 01–05, PRD 03–04, roadmap aur root, core, cli aur rules-pack ke AGENTS ko milaya. Web aur server ke AGENTS khaali hain. P0 mein dono layers nahin. Neeche 01–05 architecture ke file number aur PRD apne folder ke number hain.

| ID | Darja | File aur line | Farq aur hal |
| --- | --- | --- | --- |
| P0X-01 | Important | .github/workflows/ci.yml:61, roadmap/phase-00-roadmap.md:36–40,66–67 | CI sirf fresh fetch aur offline load tak thi. Ab fetch-smoke mein offline repair, concurrency, hash, network, download ginti aur 7 interruptions bhi laazmi |
| P0X-02 | Important | core/src/verdict.rs:95–99, PRD 03:13, PRD 04:25 | JSON mein missing aur corrupt par command ghayab thi. Ab dono mein fetch command aur text mein sirf aik hint. Golden r6-missing.json aur r6-corrupt.json isi liye badle |
| P0X-03 | Minor | core/src/render/text.rs:76–83, 05:31 | Text ka WARNING ab WARN. warning.txt dobara badli. JSON mein WARNING wahi |
| P0X-04 | Minor | scripts/p0_privacy.py:116, 05:31 | Pehle NO_COLOR hamesha set tha. Ab pipe, flag aur sab verdict ke terminal rang ke 8 cases |
| P0X-05 | Important | scripts/p0_contracts.py:136,225, 04:45–48,72 | Cache root ke baghair check aur poori exit tarteeb ka imtehaan kam tha. Ab 5 cache aur 12 tarteeb ke naye cases |
| P0X-06 | Important | PRD 03:12,35 aur 04:42,63 | Claude. Maloom magar unsupported profile R3 run_error NOT_SUPPORTED hai aur documents khaali. Verdict UNSUPPORTED document D5 par hai |
| P0X-07 | Important | PRD 03:37, 02:110 | Claude. RULES_ERROR naam ka wire code nahin. Missing, corrupt aur mismatch ke teen codes hain |
| P0X-08 | Minor | 01:34–41, cli/src/app.rs:9, cli/src/guard.rs:9, rules-pack/src/explanations.rs:1 | Claude. Parser, panic guard aur loader alag files mein hain. Dhancha purana hai |
| P0X-09 | Minor | 01:55–80, core/src/engine/mod.rs:10–22 | Claude. Adapter crate tak mehdood, Info, Finding aur EngineError::Failed istemal hote hain. Bahar ke JSON aur exit par farq nahin |
| P0X-10 | Minor | 01:136, core/src/input.rs:189–210 | Claude. Findings ki masking aur wazahat D7/D8 se pehle hoti hain. Faisla severity aur checks par hai |
| P0X-11 | Minor | 02:186, core/src/engine/einvoice.rs:507–527 | Claude. Engine aur profile ka mel core test mein hai. Data crate mein engine dependency mana hai |
| P0X-12 | Minor | 02:111, core/AGENTS.md:35 | Claude. report-v0.schema.json ka zikr hai, repo mein file nahin. P0 ki machine jaanch 35 golden JSON se hai |
| P0X-13 | Minor | 03:85, deny.toml:12–18 | Claude. BSD-2 global list mein nahin. webpki-roots ki mehdood CDLA exception bhi darj karein. License policy nahin badli |
| P0X-14 | Minor | 04:1, AGENTS.md:25 | Claude. Baad ki hosted layer api/ aur server/ dono naam se likhi hai |
| P0X-15 | Minor | 05:17–20, core/src/render/text.rs:72,109–115 | Claude. Misaal PASS aur summary mein zero ki ginti mukhtasar karti hai. Renderer poori ginti deta hai |
| P0X-16 | Minor | PRD 04:11, examples/github-actions.yml:35 | Claude. UF-03 mein report artifact hai. Misaal stdout aur exit deti hai. File mein redirect aur artifact ko rakhna istemal karne wali team ka alag qadam hai |
| P0X-17 | Minor | AGENTS.md:17,37,41, versions.lock.json:1–13 | Claude. Stage 7 ke aam matn mein P0 ka manzoor dhancha aur versions alag se wazeh karein |

**Done ki jaanch.** P0-00 se P0-03 ke record aur ADR-005 dekhe. P0-03a se P0-06 ke local acceptance pass, P0-04a ki dono files jaisi milin waisi pass. Blocker 0. Console ke mutabiq scope, tests aur negative cases, input, masking, error, concurrent fetch, code size (sab se bari Rust file 596 lines), decision notes, Roman Urdu report aur handoff tayyar. DB, migration, staging, deploy aur UI is prototype mein laagu nahin. PRD ya architecture ki ghalat lines owner ki hidayat se sirf report ki hain. Console ka alag projects/invoicespan.md nahin mila. Claude ka alag review abhi baqi hai.

**Aakhri GitHub jaanch.** [0.0.25 · 5406a33 · run 50079523988](https://github.com/hafizahmedzia/invoicespan/actions/runs/50079523988) pehli koshish mein pass. GitHub par annotated tag aur development ke commit ek hain. Har run ke commit ka dobara milaan kiya.

| Job | Nateeja | GitHub log se |
| --- | --- | --- |
| checks | Pass | Versions, gitleaks, fmt, Clippy, workspace tests aur deny |
| fetch-smoke | Pass | Offline 10/10, dono 0, recovery 7/7, download calls 0, 0, 1. Ghalat local skeleton par hash |
| conformance | Pass | 581/678, 590/590, 2 negative controls, CLI 79, cause aur 6 retry controls |
| privacy | Pass | 78/78 disk aur privacy checks |
| coverage | Pass | 22 fatal, 43 BT/BG, 7/7 nakami tests, 24/24 samples, workflow misaal |

**Done (Phase 0)**

- [x] Tamam units ki acceptance, P0-06 samet. Koi Blocker nahin.
- [x] Aakhri tag par paanchon CI jobs pass. Tests 1–8 aur Break-It ki 17 rows dono jagah jaanchi gayin. Ginti upar dono dauron mein barabar hai.
- [x] Console ki laagu Definition of Done, Roman Urdu report aur status update.
- [x] Handoff ki aakhri line mein Claude ka agla kaam.

**Disk.** Codex ke invoicespan-p0-final folder mein 6.03 GiB tha. Cargo se teen build folders saaf kiye. Dono aarzi OrbStack containers band aur remove hue. Copy, Cargo ka samaan, test data, diff aur saboot taqreeban 673 MiB rahe. Rust image alag taqreeban 1.93 GiB hai. Koi data volume nahin mitaya.

**Owner ke liye.** Phase 0 ka technical prototype mukammal hai. Code aur test ke P0X-01–05 ka hal hua. P0X-06–17 Claude ke liye hain. OpenPeppol license ka jawab, demand test aur [upstream #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) Pending hain. Bahari pilot ruka hai. Koi rabta, release, staging ya production ka kaam nahin kiya.
