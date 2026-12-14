Document Status: In Use (14 December 2026, P0-00b ki jaanch ka record)

# InvoiceSpan · P0-00b ki dobara jaanch

**Faisla — Abhi P0-01 ka code shuru na karein.**

18 purani kamiyon mein **11 band, 6 adhoori aur 1 ka hal ghalat** hai.

Inhi durustiyon se mutalliq neeche **3 Blocker, 3 Important aur 1 Minor** hain. Inhein 18 mein dobara jama na karein.

Pehle file ka naam mehfooz karein, adhoore rule test ko kamyab ginne ka raasta band karein aur JSON ke do mukhtalif waday suljhayein.

Chhe sawal abhi owner ke paas hain. `P0 Build Approved` bhi alag se baqi hai.

## Kis cheez ki jaanch hui

14 December 2026 ko [pehli report](codex-p0-gap-finder-2026-12-14.md), [Claude ka jawab](claude-p0-gap-fixes-2026-12-14.md) aur [0.0.8 se 0.0.9 ka farq](https://github.com/hafizahmedzia/invoicespan/compare/0.0.8...0.0.9) milaye. `git diff 0.0.8 0.0.9` mein 27 files, 578 lines ka izafa aur 309 ki kami hai. Neeche line numbers `ed7a572` ke hain. **Band** ka matlab dastavez mein purani kami ka munasib hal aur jaanch ka raasta maujood hai. Is se chalti app ka test pass hona sabit nahi hota.

**Hawale** — [A0 versions](../architecture/00-version-lock-matrix.md), [A1 engine](../architecture/01-system-architecture.md), [A2 JSON](../architecture/02-data-model.md), [A3 privacy](../architecture/03-security-architecture.md), [A4 commands](../architecture/04-api-contracts.md), [A5 terminal](../architecture/05-ui-design-system.md), [P1 scope](../prd/01-prd.md), [P2 roles](../prd/02-roles-permissions.md), [P3 qaiday](../prd/03-business-rules-state-machines.md), [P4 safar](../prd/04-user-flows.md), [R roadmap](../roadmap/phase-00-roadmap.md), [B brief](../briefs/codex-p0-build-2026-12-14.md), [ADR-004](../decisions/ADR-004-p0-prototype.md).

## 18 kamiyon ka hisaab

| ID | Haal | Kya mila |
| --- | --- | --- |
| P0G-01 | Adhoora | A1 134–139 aur R 26–27 mein rule aur poori invoice alag hain. Adhoori jaanch ya ghalat shiddat par job rukne ki shart baqi hai. P0R-02. |
| P0G-02 | Adhoora | A3 24–52 mein parser aur schema ka asal matn rok diya. Bina mask list ke path aur chhoti values ka raasta khula hai. P0R-01. |
| P0G-03 | Adhoora | A2 7–13 mein pins ek jagah hain. Engine dono stylesheet hashes deta hai, phir bhi misaal khaali hai. P0R-03 aur 05. |
| P0G-04 | Band | A4 30–84 mein pehli rukawat ka qaida hai. Maloom magar unsupported profile par 4, supported profile ke ghaib pack par 5, usi pack ke saath CreditNote par 4. R 28 mein milay-julay cases hain. |
| P0G-05 | Adhoora | A2 64–104 mein file aur run alag hue. R4, panic aur rules list ki nakami par ek hi JSON ki shakal abhi tay nahi. P0R-03. |
| P0G-06 | Band | A0 7–9, A1 84–107 aur R 17–18 mein exact package, features, offline load aur dono laazmi stylesheets ki jaanch rakh di. Amli saboot P0-01/02 mein aayega. |
| P0G-07 | Ghalat | A4 104–110 ka tarjeeh wala qaida durust hai. R 30 ke laazmi exit 5 aur P3 42 ke har nakami par purani haalat barqarar rehne ke daaway source se nahi milte. P0R-04. |
| P0G-08 | Band | A1 63–75, 99–107 aur R 27 mein ID ke baghair finding, schema ki ghalti aur adhoori stylesheet alag hain. Khaali location ka milaan neeche hai. |
| P0G-09 | Adhoora | A3 54–58 mein library aur terminal ki zimmedari alag hai. P2 10,14 aur CLI ki hidayat mein manzoori ka darja saaf karna hai. P0R-05. |
| P0G-10 | Band | A4 130–135 aur R 32 mein sambhalne layak panic par generic paigham, khaali stdout aur 3 ka alag test hai. Achanak process band hone ki had bhi likhi hai. JSON ka istisna P0R-03 mein hai. |
| P0G-11 | Adhoora | A1 141–151 aur R 17–22 ne jobs ki tarteeb durust ki. R4 ki jaanch us ki implementation se ek unit pehle maangi gayi. P0R-06. |
| P0G-12 | Band | P1 34–45 aur R 21–22 mein aarzi rule list, hafta 2 ka badlao, source se install aur chaar alag paimane maujood hain. Rabta aur tareekhein owner ke paas hain. |
| P0G-13 | Band | A4 86–93 aur R 39–51 mein byte ki had, stdin, folder, symlink, order aur file mitne ka nateeja hai. Had ki manzoori baqi hai. |
| P0G-14 | Band | A3 72–77 aur R 17 mein har package aur bahari file ka record P0-01 mein hai. Pilot ki ijazat aur license ka jawab baqi hain. |
| P0G-15 | Band | [Docs README](../README.md) 16–26 aur R 8,16–17 mein faislon ki tarteeb, Draft ki had aur code ke liye alag haan saaf hain. |
| P0G-16 | Band | P4 9–12 aur A5 9–29 mein dono commands, BT map, warning ki misaal aur aakhri teen lines ka purana farq door hai. |
| P0G-17 | Band | Briefs, reports aur ADRs ke shuru mein haisiyat likhi hai. ADR-002 se issue ki jaari khabar status mein gayi. Faisle ki direction nahi badli. |
| P0G-18 | Band | A1 50–80 aur A4 137–156 mein ek engine, ek public `check` aur chhoti library ki had saaf hai. |

## Dobara jaanch mein baqi masle

### P0R-01 · Blocker · File ka naam bina jaanch ke nikal sakta hai

**Saboot** — A3 24, 43–52 aur A2 71–73, A4 55–60, 88–92, A5 27. D1–D4 par file na parhi jaye to hassas values ki list nahi banti. Phir bhi text aur JSON mein raasta maanga gaya hai. Misal ke taur par `TESTBANK777.xml` kharab XML ho to parser ka paigham rokne se naam nahi chhupta. Durust file par bhi path mein sirf 3 ya zyada harf badalte hain. R 31 mein chhoti values aur file ka naam dono jaanchne hain. [Engine message ki khaali jagah bhi badalta hai](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L574-L582), is liye do spaces wala farzi naam ek space mein aaye to seedha milaan chook sakta hai.

**Hal aur tasdeeq** — Claude code ki manzoori se pehle A2/A3/A5 mein masked mode ka mehfooz raasta tay kare. Tajweez hai ke raw path ki jagah input number dikhayein, khaas taur par jab values ki list ban na sake. Badli hui spaces aur chhoti values par bhi jaanch ho. Jab asal paigham mehfooz banana mumkin na ho to sirf apna tayyar paigham dein. Codex P0-02/03 mein kharab, na milne wali, bari aur durust file ke farzi naam, 1–2 harf aur do spaces wali value ko text, JSON aur stderr par janche. Yeh docs ka khatra hai, kisi asal invoice ka leak nahi dekha gaya.

### P0R-02 · Blocker · Jaanch na chali ho to bhi rule ki kamyabi gin sakte hain

**Saboot** — A1 97–107, 136–139 aur R 26–27. `success` mein rule ka na lagna tawaqqo hai. Agar usi ki stylesheet nahi chali to bhi woh ID nahi milegi. Doosri misaal mein `warning` ki jagah `fatal` aa jaye to ID maujood hai. Dono ghalat ginton ki likhi hui tareef se yeh farq chhoot sakta hai. [Engine kabhi report ke andar bhi stylesheet ki nakami deta hai](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/validator.rs#L570-L599).

**Hal aur tasdeeq** — Claude R Test 1 mein likhe ke har laagu Invoice case mukammal chale, har mutawaqqa ID aur shiddat mile aur koi tawaqqo be-nateeja na rahe. Crash, chhooti stylesheet, be-wajah chhora hua case, ghalat shiddat ya khaali test set par job fail ho. Sirf pehle se bataye hue CreditNote aur Order alag ginein. Codex P0-02 mein R001 ke `success` case par stylesheet hata kar aur ek warning ka darja badal kar dono nakamiyan dikhaye. Doosri wajah se poori invoice FAIL ho sakti hai.

### P0R-03 · Blocker · Ek hi haalat ke liye do JSON nateeje

**Saboot** — A2 9–12, 17, 29–34, 68–70, 83–104 aur A4 38–49, 98, 115, 132–135. R1 ke ilawa hamesha JSON ka wada hai jabke panic par stdout khaali hai. R4 par values dikhane ki darkhwast mana hoti hai, lekin `masked` ka qaida sirf flag ka zikr karta hai. `rules list` mein cache ka raasta tay na ho to `cache_dir` ki value ghayab hai. `READY` ki misaal mein sources khaali hain. Engine ki [dono stylesheets](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/catalogue.rs#L1438-L1462) aur [unke poore hashes](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L156-L162) milte hain, magar `stylesheets` ke andar har entry ki shakal nahi di gayi.

**Hal aur tasdeeq** — Claude A2 aur A4 mein ek hi jadwal de. R1 aur panic ke istisne, R4 par asal mein lagi masking, R2–R6 par file ki saari gintiyan zero aur `exit_code` run se, list ki nakami par `cache_dir` ki qeemat aur `run_error` ka object likhe. Tay kare ke load hue pack ki pehchan aur kisi file par waqai chali jaanch kaise alag dikhengi. Har stylesheet ka naam, version aur poora SHA-256 darj karne ki misaal de. Codex P0-02/03 mein in sab ka muqabla pehle se tayyar mutawaqqa output se kare. Panic par khaali stdout ko JSON samajh kar parse na kare.

### P0R-04 · Important · Download ki jaanch mein shuru ki haalat ghayab hai

**Saboot** — A4 104–110, P3 42 aur R 30. [Source hasil karne ka silsila](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L408-L447) har file alag dekhta hai. Local file ghayab ho to pehle ki sahi download kaam aa sakti hai, phir network ki baari hai. Maujood local file ka hash ghalat ho to wahi ruk jata hai. [Kharab pack badalne ke liye do renames](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L309-L317) hote hain. Darmiyan mein rukne par purana `Invalid` ab `Missing` ho sakta hai. Purani haalat hamesha barqarar rehne ka wada zyada hai.

**Hal aur tasdeeq** — Claude P0-02 se pehle R Test 5 mein `check` aur `rules fetch` alag likhe. Adhoora folder, koi purani download nahi aur network band ho to fetch 5. Wahi folder aur baqi sahi files pehle se download hon to kamyabi mumkin hai. Kharab pack par `check` 5 aur `fetch` marammat ki koshish kare. Codex in sab aur darmiyan mein rukne ke baad dobara fetch ka test rakhe. Aadha pack kabhi ready na gina jaye.

### P0R-05 · Important · Tajweez aur manzoori ka farq

**Saboot** — P3 18 mein pins ka zikr `Approved` aur P3 22 mein wohi authority `Candidate` hai. P2 10 mein CI ki pabandi `Approved`, P2 14 aur A3 57 mein us ki exact shart `Candidate` hai. [CLI ki hidayat](../../cli/AGENTS.md) 26–28 mein pabandi seedhi likhi hai. Report banane ka manzoor maqsad aur us ka tareeqa alag darj karna zaroori hai.

**Hal aur tasdeeq** — Claude owner ke faislon 1 aur 4 ke baad P2, P3, A2, A3 aur CLI mein ek jaisi haisiyat likhe. Tab tak un sawalon ko haan na samjhein. Codex P0-02 se pehle BR-08/12 aur R4 ki shart ko faisle se milaye. Terminal ki jaanch mein stdout aur stderr ko alag redirect karke aur `CI` set/unset karke dekhe.

### P0R-06 · Important · R4 ki jaanch us ke kaam se pehle hai

**Saboot** — R 18–19, 28–32 aur A2 86. P0-02 mein har error code aur R2–R6 ka test maanga hai. `SHOW_VALUES_NOT_ALLOWED` ka R4 aur us ki pabandi P0-03 mein rakhi hai. B 43,53 ka tag khulasa bhi masking P0-03 par dikhata hai jabke asal kaam P0-02 mein hai.

**Hal aur tasdeeq** — Claude P0-01 se pehle roadmap mein ek tarteeb likhe. Misal ke taur par P0-02 mein hamesha masked output aur R4 ke siwa doosre tests, P0-03 mein option, R4 aur us ka JSON test ek saath. Doosra raasta poora R4 P0-02 mein lana hai. Codex dono units mein us waqt laagu tests ki ginti de. Chhora hua test kamyab na gine.

### P0R-07 · Minor · JSON ki table mein ek izafi khaana

A2 81 mein `FAILED` aur `NOT_RUN` ke beech seedha vertical bar hai. Table ki doosri rows mein do khaane hain, yahan teen bante hain. Claude agle docs round mein dono ke darmiyan “ya” likhe ya nishan escape kare. Codex table dobara janche. Asal file is jaanch mein nahi badli.

## Engine 0.4.0 ka milaan

[Published package](https://static.crates.io/crates/einvoice-validator/einvoice-validator-0.4.0.crate) memory mein parh kar SHA-256 `36c8aa690ea73e43a4b74991dab223c9cfb229f02e20725770c75b43e2edcab0` ko pehle ke registry record se milaya. Package ka [source commit](https://github.com/einvoice-validator/einvoice-validator/tree/64e044033c718bc78e3c79b2ef9c79ec5f7dd583/crates/einvoice-validator) `64e0440` hai. Neeche source se tasdeeq hai. Runtime saboot baqi hai.

| Hissa | Nateeja |
| --- | --- |
| Load R6 | [Cache](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/cache.rs#L71-L103) ka `at` seedha object deta hai, `new` ghalti de sakta hai. Folder fetch ke waqt banta hai. [Catalogue](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/catalogue.rs#L1131-L1147) ka `fetched_rule_set`, `Some(Syntax::Ubl)` aur `Result<Option<…>>` sahi hain. [status aur load_rule_set](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/cache.rs#L124-L209) bhi milte hain. `Invalid` mein wajah hoti hai. R6 par 5 InvoiceSpan ka faisla hai. |
| Pehchan | [Pins](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/pins/fetch-peppol.pins) mein Peppol 3.0.22, archive `0bec0d84c444…`, skeleton `f87dbacccf4a…` aur alag CEN `06a850a48703…`, Peppol `8c318aad5a3f…` hain. [Fetch](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L245-L256) archive aur skeleton leta hai. Compiled files ki pehchan alag rakhein. |
| Takmeel D7 | [validate_with](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/validator.rs#L483-L502) ko options ka reference milta hai. [is_complete](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L354-L373) sirf mili hui stylesheets dekhta hai. A1 ke mutabiq UBL 2.1, `unchecked_schema` aur `no_scenario` khaali, dono mutawaqqa naam aur dono ki `failure` khaali bhi janchein. [Schema validation](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/validator.rs#L1041-L1109) ka alag `schema_ran` flag nahi. P0-02 mein sirf schema ki ghalti wali misaal se saboot dein. |
| Errors D6–D8 | [Error variants](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/error.rs#L13-L132) A1 111–122 se milte hain. `NotXml` aur depth par 2, baqi validate errors aur anjaana variant 3. XSD error ke saath `Transform` report ki `failure` ban sakta hai, tab D7 par 3. Sirf XSD ki ghalti aur mukammal jaanch par D8 mein 1. [Finding](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L129-L150) ki ID optional hai. Engine location ko [khaali string](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L546-L552) de sakta hai. Adapter usay A2 ke `null` mein badle. |

## Owner ke faisle aur dobara jaanch ka raasta

[Chhe sawalon ka asal matn](claude-p0-gap-fixes-2026-12-14.md#owner-ke-sawal-meri-tajweez-ke-saath) abhi **Pending** hai. Kisi sawal ka jawab is report mein tay nahi hua.

- **1–4** ka asar values, file ki had, XML aur rules ki pehchan par hai. Docs mein had **20 MiB = 20,971,520 bytes** hai. 20 MB ka decimal matlab 20,000,000 bytes hai. Faisle mein bytes likhein. In sharton par amal se pehle tasdeeq chahiye. R 17 ke P0-01 workspace ke liye in mein se kisi ek ko alag se laazmi dependency nahi paya.
- **5** ka jawab rabte aur tareekhon se pehle chahiye. **6** ka jawab bahari pilot se pehle chahiye. Koi rabta, email ya license ki manzoori is kaam mein nahi hui.
- **P0-01 ki rok** R 8,16–17 ke mutabiq teen khule Blocker aur owner ki alag build manzoori hain. P0-01 mein exact package ke saath fetch aur internet band karke load ka saboot chahiye. Us ke baad P0-02 mein rule aur poori invoice ki alag jaanch.

**Tasalli** — Teen dafa milaan kiya. Pehle 18 jawabon se badli files tak, phir source aur nakami se JSON aur tests tak, phir roadmap, ijazat aur report se ulta milaan. Aakhri daur mein koi naya Blocker ya Important nahi mila. Dono JSON misaalon ki likhawat aur ginti jaanchi. Build, Cargo, engine, privacy, CI aur Peppol tests nahi chalaye. P0-00b mein sirf dastavezon aur published source ki jaanch thi. Seekh yeh hai ke rule ka na dikhna tabhi saboot hai jab us ki jaanch chalne ki bhi tasdeeq ho.

**Owner ke liye khulasa** — Claude pehle P0R-01 se 03 ka hal docs mein likhe aur P0R-04 se 06 ka waqt roadmap mein rakhe. Codex phir badli hui jagahon ka milaan kare. Aap ki alag haan tak coding ruki rahegi.
