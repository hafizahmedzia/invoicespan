Document Status: In Use (14 December 2026, P0-00 ki jaanch ka record)

# InvoiceSpan • P0-00 • Code se pehle docs ki jaanch

**Nateeja — Abhi P0-01 shuru na karein.** Paanch Blocker, das Important aur teen Minor findings hain. Sab se pehle test ka sahi matlab, invoice data ki hifazat aur rules ki pehchan tay karein. Phir input aur JSON ke takraao door karein. D-01 se D-08 ki manzoori apni jagah hai. Prototype ke code ki ijazat alag hai.

**Jaanch ki bunyaad** — [Development ka 0.0.7 snapshot](https://github.com/hafizahmedzia/invoicespan/tree/f8e8db22f21fbf5f51180aefa11b32da0714a31d), [P0-00 brief](../briefs/codex-p0-build-2026-12-14.md), Console Gap Finder ke architecture aur phase modes aur PRD ka silsila. Report Codex ne likhi. Tareekh 14 December 2026 hai. Har line number isi snapshot ka hai. Jahan nateeja sirf source parhne se nikla hai, amli jaanch alag likhi hai.

## Hawale

- **PD** [Product design](../prd/00-product-design.md). **P1–P5** [Scope](../prd/01-prd.md), [Roles](../prd/02-roles-permissions.md), [Business rules](../prd/03-business-rules-state-machines.md), [Safar](../prd/04-user-flows.md), [Pages](../prd/05-page-inventory.md).
- **A0–A5** [Versions](../architecture/00-version-lock-matrix.md), [System](../architecture/01-system-architecture.md), [Model](../architecture/02-data-model.md), [Security](../architecture/03-security-architecture.md), [CLI](../architecture/04-api-contracts.md), [Terminal](../architecture/05-ui-design-system.md).
- **R** [Phase 0 roadmap](../roadmap/phase-00-roadmap.md). **M** [Master roadmap](../roadmap/master-roadmap.md). **B** [Build brief](../briefs/codex-p0-build-2026-12-14.md). **T** [Claude ka engine test](engine-test-2026-12-14.md).
- **ADR** [Index](../decisions/README.md), [001](../decisions/ADR-001-public-open-source.md), [002](../decisions/ADR-002-engine-slot.md), [003](../decisions/ADR-003-v1-hadein.md), [004](../decisions/ADR-004-p0-prototype.md). [Root](../../AGENTS.md), [core](../../core/AGENTS.md), [CLI](../../cli/AGENTS.md), [rules-pack](../../rules-pack/AGENTS.md), [source of truth](../repo-map/01-source-of-truth.md).
- **Darja** — Blocker ko code ki haan se pehle docs mein band karein. Important ka zimmedar aur unit abhi likhein. Minor ko agle docs round mein dekhein. Har item mein kami ka saboot Pakka hai jab tak Pending ya Andaza alag na likha ho. Tajweez naya manzoor shuda faisla nahi hai.

## Paanch Blocker

### P0G-01 · Official rule test ko poori invoice ka faisla samajhne ka khatra

**Jagah aur saboot** — R 13, 21–24, 40 aur A1 138 mein official tests ki shart ghalat PASS zero hai. T 23–42 mein 678 unit cases aur badli hui files alag hain. [Peppol 3.0.22 ke unit-UBL folders](https://github.com/OpenPEPPOL/peppol-bis-invoice-3/tree/3.0.22/rules) ki XML dobara ginne par 678 cases mein **581 Invoice, 93 CreditNote aur 4 Order** nikle. [R041](https://github.com/OpenPEPPOL/peppol-bis-invoice-3/blob/3.0.22/rules/unit-UBL-PEPPOL/PEPPOL-COMMON-R041.xml) mein Order hai. [R001 ka pehla case](https://github.com/OpenPEPPOL/peppol-bis-invoice-3/blob/3.0.22/rules/unit-UBL-PEPPOL/PEPPOL-EN16931-R001.xml) khaali ProfileID ki maujoodgi par us ek rule ki kamyabi maangta hai. Poora document doosri wajah se reject ho sakta hai.

**Asar** — P0 CLI sirf UBL Invoice leti hai. Har document reject karne wala tool bhi sirf ghalat PASS ginne par kamyab lag sakta hai. 581 ko bhi poori durust invoices na ginein.

**Claude · P0-00 ki durusti** — R mein do alag natije maangein. Rule ki jaanch mein har expected ID, darja aur success ka milaan. CLI mein poori farzi files par PASS, FAIL, warning, INCOMPLETE aur baahar ke types par exit 4. Har set mein kul, chale, chhore, wajah, ghalat pass aur ghalat reject likhein. 12 reference crashes ko match na ginein. **Codex P0-02** mein ek aisa case dikhaye jahan R001 ka apna nateeja sahi aur poori file fail ho. P0-01 ke khaali crates se yeh job chalne ki shart na jorein.

### P0G-02 · Masking nakam ho to bhi output nikal sakta hai

**Jagah aur saboot** — ADR-004 D-05, P3 BR-09/10, A1 126–132 aur A3 20–43. A3 mein 3 ya kam characters, file ka naam aur kuch output fields masking se bahar hain. XML parhne mein nakaami par khaali set ko kaafi maana gaya hai. [Engine ka decoder](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/validator.rs#L890-L911) UTF-16 aur kuch purani encodings bhi parhta hai. Dono readers ki nakaami ek jaisi hone ki guarantee nahi. [Schema error ka message](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-xsd/src/error.rs#L183-L197) asal value la sakta hai.

**Asar** — Chhota naam, file ke naam mein customer ID, ya doosre reader ka error JSON, stderr ya CI ki report mein reh sakta hai. Har string par andha badlao rule ID aur hash bhi bigaar sakta hai. R 13–14 mein output P0-02 mein aur masking baad mein hai.

**Claude · P0-00 ki durusti** — Dono readers ka qabool-shuda input aur output ki har qisam ka qaida likhein. Masking set na banne par asal message kabhi na nikle. Parse ki kharabi aur andarooni masking ki nakaami ka alag nateeja rakhein. Shuru se mehfooz khulasa dein. Short values, path aur schema ki ghalti ka test likhein. **Owner** local par values dikhane ki had ki tasdeeq kare. **Codex P0-02/03** mein farzi pehchani values se stdout, stderr, JSON, panic, file name aur disk jaanche.

### P0G-03 · Rules ki pehchan ke liye do mukhtalif qaiday

**Jagah aur saboot** — P3 BR-08/12 metadata se version aur hash maangte hain. A2 16, 62–85 mein `rules_sha256` hai lekin profiles mein hash nahi. A3 45–49 sirf engine ke pins maanta hai. [Catalogue](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/catalogue.rs#L744-L773) mein Peppol archive, ISO skeleton aur do compiled stylesheets ke alag hashes hain. T 10–16 mein match ka zikr hai, poori hash values nahi.

**Asar** — Do reports mein ek hi naam se doosri file ka hash aa sakta hai. Ghalat pack pakarne aur purana nateeja dobara banane ka paimana wazeh nahi.

**Claude · P0-00 ki durusti** — Ek authority aur har hash ka matlab tay kare. Meri tajweez hai ke engine ke pins asal source hon. Report mein release archive aur chalne wali dono stylesheets ki pehchan alag ho. Agar sirf ek number dikhana hai to kis file ka hai wazeh karein. Missing pack par hash ghara na jaye. **Owner** BR-12 mein authority badalne par tasdeeq kare. **Codex P0-02** mein badle manifest, ghalat file, ghalat version aur text/JSON ke milaan ka test kare.

### P0G-04 · Ek hi input par 2, 3, 4 ya 5 aa sakta hai

**Jagah aur saboot** — P1 30, P3 12–14, 36–38, A1 95–105, 119–134, A2 79–85, A4 22–41, R 26–38. P0 mein XRechnung baahar hai magar us ka ID metadata mein nahi. Anjaana ID 2 hai aur maloom magar unsupported profile 4. [Syntax::detect](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/detect.rs#L10-L33) Invoice aur CreditNote dono ko Ubl kehta hai. Malformed XML aur anjaan root ka farq sirf is se nahi milta. [Error::Unsupported](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/error.rs#L39-L74) mein DOCTYPE aur kuch encodings bhi aati hain. A1 unhein 3 aur R 28 DOCTYPE ko 2 kehta hai.

**Asar** — Khaali cache ke saath `peppol@3.1.0` ya kharab XML ka nateeja sirf check ki tarteeb se badal sakta hai. Folder ki sakht tareen exit code wali tarteeb ek document ke andar ki tarteeb nahi batati.

**Claude · P0-00 ki durusti** — Argument, maloom unsupported ID/version, file ki durusti, namespace ke saath root, cache aur engine ka silsila ek table mein likhe. Kam az kam missing profile, xyz, XRechnung, anjaan version, CreditNote, ghalat namespace, DOCTYPE aur missing cache ko akela aur ikattha dikhaye. **Owner** koi Approved code badle to faisla kare. **Codex P0-02** har row ka aakhri code aur report janche.

### P0G-05 · JSON mein run ki ghalti aur file ki ghalti ka farq adhoora

**Jagah aur saboot** — A2 9–60, 120, A4 19–25, 36–41, 68–81 aur R 22–24. A2 ka har `run_error` exit 5 aur documents khaali karta hai. Lekin khaali folder 2 hai, unsupported version 4 hai aur engine load file jaanchne se pehle ruk sakta hai. `rules list --format json` ka schema aur core ki list function ka zikr nahi. Misaal mein summary 3 documents, 3 findings aur 2 explanations ginti hai, array mein sirf ek document aur ek explained finding hai. `RunReport` ki list mein `schema_version` bhi nahi.

**Asar** — CI ko pata nahi chalega ke report bani, input hi ghalat tha ya ek file reh gayi. Har JSON ko aik hi sample se verify karna mumkin nahi.

**Claude · P0-00 ki durusti** — Check, list, command parse failure aur run failure ka stdout/stderr, zaroori aur ghair-maujood fields, ginti aur exit likhe. Batch ke darmiyan read failure aur engine failure par baqi files ka qaida de. Summary ke numbers dobara documents se niklein. **Owner** agar JSON Schema ki automatic jaanch ke liye D-03 se bahar tool chahiye to pehle manzoor kare. **Codex P0-02** har soorat ki misaal aur machine se jaanch de.

## Das Important findings

### P0G-06 · Exact package ka saboot aur engine ki mukammal jaanch

**Saboot** — A0 16–19 “isi par” kehta hai. T 12 mein 5 Dec ka main hai. Published 0.4.0 ka commit [64e0440](https://github.com/einvoice-validator/einvoice-validator/tree/64e044033c718bc78e3c79ec5f7dd583) 10 Nov ka hai. [Farq](https://github.com/einvoice-validator/einvoice-validator/compare/v0.4.0...5343a8a405f1ac050a2675b9bfcd21b24bbf0d34) mein validator aur XSLT execution ki source files bhi hain. T se release build ke exact features sabit nahi. A1 104–109 mein stylesheet ki tadaad ka check hai, required XSD ki pehchan aur `unchecked_schema` ka check nahi.

**Asar aur hal** — Purane test ka nateeja naye build par khud laagu nahi hota. **Claude** P0-01 ki shart mein exact dependency graph, enabled features aur test ka hawala likhe. **Codex** manzoori ke baad P0-01 mein fetch-only smoke test aur P0-02 mein dono mutawaqqa stylesheet naam, UBL 2.1 schema aur failure ko janche. Koi laazmi jaanch chhootne par PASS band. Agar fetch-only waqai na chale to kaam rok kar owner se D-02 ka faisla le.

### P0G-07 · Offline fetch aur purane cache ka wada

**Saboot** — A1 113–115, P3 42, R 33–36. [Fetch ka source](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L408-L446) `from_dir` ke baad pichli download aur phir network aazma sakta hai. [Ready cache](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L218-L235) ho to offline bhi fetch kamyab ho sakta hai. [Repair](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L309-L317) mein purane target ko badalne ke liye do renames hain.

**Asar aur hal** — “Offline hamesha 5” aur “dono fetch ek saath hamesha kamyab” ka saboot nahi. **Claude** P0-02 se pehle `--from-dir` ko sirf local ya tarjeeh ke taur par saaf likhe. Ready, missing aur invalid ko alag kare. **Codex** network band kar ke paanch haalat janche. Pehli fetch, ready cache, adhoora local source, do fetch aur beech mein band karna. Corrupt cache ko ready na ginein. `check` par network kabhi nahi.

### P0G-08 · Schema ghalti, missing ID aur failed stylesheet ka nateeja

**Saboot** — A1 63–79, 104–109 aur A2 28–45 mein finding ki ID aur XPath lazmi dikhte hain. [Finding.id](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L129-L150) optional hai. XSD error mein kind, element, line aur column milte hain. Har dafa Schematron ID ya XPath nahi milta. [Validator](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/validator.rs#L561-L590) kabhi report mein failure aur kabhi bahar Error deta hai.

**Asar aur hal** — Ghalat ID ban sakti hai, wazahat ghalat rule se jur sakti hai ya adhoori file FAIL ban sakti hai. **Claude** P0-02 se pehle missing ID/location aur schema finding ki shakal likhe. **Codex** ID ke baghair finding, XSD-only FAIL aur XSD ke saath stylesheet failure par INCOMPLETE 3 janche. `not_run` mein failed aur bilkul na chali stage ka farq rakhe.

### P0G-09 · CI mein values dikhane ke do darje

**Saboot** — P2 9–15 aur A3 34 par local-only ijazat Approved hai magar `CI=true` detection Candidate hai. A4 36 aur cli/AGENTS.md 26 ke mutabiq mana karna lazmi hai. A4 71 mein library caller seedha show_values de sakta hai.

**Asar aur hal** — CI identifier ghayab ho ya report file mein redirect ho to “sirf local” ka matlab alag niklega. **Owner** P0-03 se pehle tay kare ke non-interactive output aur library par kis ki zimmedari hai. **Claude** ek hi approved policy aur **Codex** terminal, pipe, CI on/off, JSON aur stderr ki jaanch rakhe. Faisle tak masked output sab se mehfooz hai.

### P0G-10 · Panic ka paigham aur exit 3 alag zimmedariyan hain

**Saboot** — A3 42, cli/AGENTS.md aur core/AGENTS.md ki Contract. Rust ka [panic hook](https://doc.rust-lang.org/std/panic/fn.set_hook.html) panic par paigham sambhalta hai. [catch_unwind](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html) bhi abort ko nahi pakarta. Sirf hook se exit 3 ya mukammal JSON ki guarantee sabit nahi.

**Asar aur hal** — CI ko ghair-mutawaqqa code ya adhoora output mil sakta hai. **Claude** P0-03 se pehle recoverable engine error, panic aur seedha process band hone ki had likhe. **Codex** child process mein test kare ke koi payload, backtrace ya jhoota PASS na nikle. Jaari process wali aam ghaltiyon par code 3 aur valid report alag janche.

### P0G-11 · P0 ke teen units ka kaam ek doosre par atakta hai

**Saboot** — R 12–17, A1 35–39, 138, A2 60, 103, B 35–56, 67–75. P0-01 mein khaali crates par CI hara chahiye. Conformance ko command P0-02 mein milti hai. Privacy P0-03 mein hai. `include_str!` aur BT files P0-04a mein aati hain jabke loader pehle hai. Schema validator D-03 mein alag tay nahi. P0-04a ka tag aur Claude ki branch milane ka muqam brief ki table mein nahi.

**Asar aur hal** — Pehli CI laal ya hamesha kuch checks chhore reh sakti hai. **Claude** P0-01 se pehle har unit par laagu jobs aur files ki tarteeb likhe. Pehle workspace aur secrets, phir command aur conformance, phir privacy aur content gates. Temporary farzi data sirf test mein. **Codex** P0-04a ke asal matn ke baad IDs aur coverage dobara janche. **Owner** izafi dependency ya tool ka faisla kare. Har publish par us waqt ka agla khaali tag.

### P0G-12 · Demand test ki tareekh aur tester ko tool dene ka raasta

**Saboot** — PD 239–257, P1 36, M 11, R 5–6, 17, P4 UF-01, B 69. M mein demand test P0 ke baad hai. PD mein hafta 1–2 ke maslon se P0 ke 20 rules nikalte hain. Hafta 3–4 mein tool chahiye, magar install/release P0 se baahar hai. B mein interim mutation list hai, usay badalne ka waqt nahi. P1 ki kamyabi mein 3 dohraye masle ka zikr nahi.

**Asar aur hal** — Tester bina madad ke kaise chalega aur kaunsa saboot Phase 1 kholega, dono mubham hain. **Owner aur Claude** P0-04a se pehle aik calendar, rabte ki ijazat aur asal maslon ki jagah interim rules ki haisiyat darj karein. P0-05 mein pinned source se farzi sample ka pehla run aur CI ka tareeqa dein. Public release ki zaroorat na banayein. Teen masle, do dobara istemal, aik CI pilot aur zero false PASS alag ginein.

### P0G-13 · Input ki had aur batch ka rawayya

**Saboot** — A1 119–134, A3 10, A4 26, R 26–32. 20 MiB Candidate hai. 25 MiB fail ki misaal hai. `-` do baar, file ki jagah seedha symlink, unreadable folder, valid file ke saath khaali folder aur bohat se documents ki jami hui memory ka qaida nahi.

**Asar aur hal** — Input atak sakta hai ya file chupke se chhoot sakti hai. **Owner** P0-02 se pehle had tasdeeq kare. **Claude** exact limit aur us se ek byte zyada, data parhte hue had, duplicate stdin, folder order aur per-file error likhe. **Codex** depth 256/257, 300, symlink aur file mitne ke saath janche. P0 mein directory ke andar dobara directory scan aur parallel validation jorne ki zaroorat nahi.

### P0G-14 · Rule files, license aur asal packages ki jaanch ka waqt

**Saboot** — ADR-003 Decision, ADR-004 D-02/03/07, A0 7–10, A3 53, P1 47. [Cargo manifest](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/Cargo.toml#L12-L42) mein package ki mushtarka sharaait hain. Default features band karne se Cargo ka license expression nahi badalta. [XSD package](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-xsd/Cargo.toml) mein schema notices bhi hain. Fetch ko Maven Central ka skeleton bhi chahiye. Rules ke istemal aur dobara baantne ki ijazat alag sawal hain.

**Asar aur hal** — CI ya pilot pehli dafa baahri file par ruk sakta hai. **Claude** P0-01 mein har source, version, license aur istemal ka record maange. **Codex** approved graph par cargo deny aur source notices check kare, koi broad chhoot nahi. **Owner** unresolved huqooq par pilot se pehle faisla kare. Redistribution jab tak Pending ho, official files repo ya public binary mein na daalein. Yeh qanooni clearance nahi.

### P0G-15 · Kaunsi file faisla karti hai aur kya P0 ki ijazat hai

**Saboot** — PD 1 par record hai, P1 5 par PD aakhri authority hai. Repo-map 01 scope P1–P5 ko deta hai. ADR-004 D-01–08 Agreed hain, architecture Draft hai. Console Large Project Rules 125–138 mein Draft se implementation ki ijazat nahi. A0 7 aur 18 mein latest stable aur exact engine pin ki mustasna surat ko saath parhna padta hai.

**Asar aur hal** — Purani V1 misaal P0 ka hukm samjhi ja sakti hai. **Claude** owner ki code wali haan se pehle approved P0 decisions aur Draft ke baqi candidate items ki hudood darj kare. D-02 ka exact pin barqarar rakhe. **Owner** sirf khule items aur P0 ke code ko alag manzoor kare. Puri PRD ya architecture ko abhi Locked likhna zaroori nahi.

## Teen Minor findings

- **P0G-16 · Misalon ka takraao.** P4 9 aur 12 mein fetch ka ID aur folder ka profile missing hain. A4 51–53 mein wazahat ke baghair BT dikh raha hai jabke A2 116 baqi rules par khaali list kehta hai. A4 mein R005 ko warning dikhata hai jabke [asal 3.0.22 rule](https://github.com/OpenPEPPOL/peppol-bis-invoice-3/blob/3.0.22/rules/sch/PEPPOL-EN16931-UBL.sch#L275) fatal hai. A5 10 ki “aakhri do lines” asal mein teen hain. User ki copy ki hui command fail hogi. **Claude** P0-02 se pehle misaalein milaye. **Codex** misaalon ki output tests rakhe.
- **P0G-17 · Docs ki haisiyat aur history.** Console Large Project Rules 125–151 aur 201–206 ke muqable mein dono briefs, chaar ADRs, decisions aur reports indexes aur T par shuru ka `Document Status` nahi. Docs README mein precedence aur update rule mukammal nahi. ADR-002 line 4 mein baad ka issue status bhi jora gaya. **Claude** agle docs round mein jaari haalat status mein rakhe. Accepted faisle ka purana matn dobara na likhe. Nayi direction ke liye nayi ADR aur index se rabta rakhe. Header ki purani kami ko index mein record kare. Warna purana faisla aur aaj ki progress mil jate hain.
- **P0G-18 · P0 ka izafi bojh.** A1 85, 106 aur A4 68–85 ka doosra engine, XRechnung scenario aur stable library ki zaroorat P0 mein nahi. A1 18 ka `check_document` aur A4 ka `check` bhi alag hain. **Claude** P0-02 mein ek public naam, `rules list` ke liye core ka raasta aur sirf zaroori slot rakhe. **Codex** Java adapter, compare, support report ya mustaqbil ke profiles ke liye abhi nayi implementation na banaye. D-01 ka dhancha na badle.

## Engine ki asal jaanch

**Tareeqa** — [docs.rs 0.4.0](https://docs.rs/einvoice-validator/0.4.0/einvoice_validator/), [crates.io ka published package](https://crates.io/crates/einvoice-validator/0.4.0) aur uske source ka milaan kiya. Download ko memory mein parh kar registry ke SHA-256 `36c8aa690ea73e43a4b74991dab223c9cfb229f02e20725770c75b43e2edcab0` se milaya. Package ka VCS commit `64e044033c718bc78e3c79b2ef9c79ec5f7dd583` hai. Yeh crate ka hash hai, invoice rules ka nahi.

| Jaanch | Asal rawayya aur P0 ka asar |
|---|---|
| D-02 ka sawal | [Features](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/Cargo.toml#L20-L55), [built-in](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/builtin.rs#L6-L35), [fetch](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L166-L186) aur [Peppol manifest](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/catalogue.rs#L1441-L1463) mein `cen-ubl` alag built-in hai. Fetch mein Peppol pack ki dono stylesheets aur UBL 2.1 schema ka raasta hai. **Source mein cen-ubl lazmi hone ka saboot nahi mila.** Is bunyaad par D-02 badalne ka Blocker nahi. Sirf fetch ke saath build, download aur phir offline load **Not run**. |
| Cache aur load | [Cache](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/cache.rs#L33-L124) mein `new()` Result deta hai, `at(dir)` seedha cache. ISPAN_RULES_DIR hamara override hai. [fetched_rule_set](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/catalogue.rs#L1131-L1146) ka nateeja Result ke andar Option hai. `peppol-bis-billing-ubl` aur `Syntax::Ubl` durust hain. `status(rule_set)` se Cached, Missing ya Invalid aata hai. [load_rule_set](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/cache.rs#L173-L208) se pehle version bhi milayein. Invalid aur Missing ki wajah ghum na ho. |
| validate_with | [Signature](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/validator.rs#L483-L490) doosre argument mein `&ValidateOptions` leti hai. A1 91 mein reference chhoota hai. `ValidateOptions::new().fail_closed(true)` option banata hai. [Severity](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L417-L433) mein Other ko Fatal karta hai. Is se schema ki takmeel sabit nahi hoti. |
| Report aur verdict | [Report](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L285-L379) mein rule_set, no_scenario, schema_errors aur stylesheets hain. `is_complete()` sirf maujood stylesheets ki failure dekhta hai. Zero stylesheets par bhi true ho sakta hai. [RuleSet](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/manifest.rs#L455-L486) ka schema, unchecked_schema aur expected stylesheets bhi milayein. `verdict()` se cross-check sirf mukammal run par. |
| Error | [Variants](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/error.rs#L13-L132) mein A1 ke NotXml, Limit, Io, Bundle, Checksum, NotCached, Fetch, Unsupported, OptionOutOfRange, Transform aur Internal milte hain. Pdf feature P0 mein band. [LimitExceeded](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-xpath-eval/src/limit.rs#L23-L65) mein Depth, Nesting, Stack aur TailCalls hain. Depth ka default 256 hai. Input depth 2, engine nesting, stack aur tail-call had 3 rakhne ki tajweez hai. Io aur Unsupported ka darja stage ke saath tay ho. Naya anjaan engine error kabhi PASS nahi. |

**Pin ki misaal** — [0.4.0 ki pins](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/pins/fetch-peppol.pins) mein release 3.0.22, commit `38d693d71d28d813781323a6ca97324edcc4d239`, CEN 1.3.16 hai. Archive ka SHA-256 `0bec0d84c444fd5afa3a4a2d6462e162afc157560bd100052b7e589bd94ebd13` hai. CEN stylesheet `06a850a48703…`, Peppol stylesheet `8c318aad5a3f…` aur skeleton `f87dbacccf4a…` alag hain. Yeh upstream ki expected values hain. T ke asal run ki files ke independently measured hashes nahi.

**Pending** — [Issue 57](https://github.com/einvoice-validator/einvoice-validator/issues/57) jaanch ke waqt open tha. 3.1.0 ke badle hue rules se mili kamyabi official 3.1.0 support nahi. P0 mein exit 4 ka imtehan chahiye. Is waqt naya engine, Java fallback ya issue par jawab dena is kaam mein shamil nahi.

## Silsila aur tests

Neeche “likha” se muraad roadmap mein shart hai. Kisi row ko chal chuka test na samjhein.

### Har safar se output tak

| Safar | User flow aur page | P0 unit aur kami |
|---|---|---|
| J1 ghalti aur sudhaar | UF-02, UF-04, UF-05 → PG-01, PG-06 | P0-02/04. File, folder aur stdin ki ek jaisi finding aur durusti ke baad PASS ka poora test jorein. Folder command P0G-16. |
| J2 compare | UF-06 → PG-03 | Phase 1. 3.1.0 milne se pehle P0 mein compare nahi. |
| J3 CI | UF-03 → PG-02 | P0-02/03/05. JSON ki kharabi, artifact aur batch ke tests P0G-05/09. |
| J4 pehli dafa | UF-01 → PG-05, PG-06 | P0-02/05. Source se pehla run aur offline cache P0G-07/12. |
| J5 aur J7 support | UF-07 → PG-04 | Phase 1. P0 mein support report nahi. Aam JSON ko safe support report na kahein. |
| J6 wapsi | UF-08 → PG-05 | Update/use Phase 1. Purane cache ki hifazat P0 ka test hai. |
| J8 maintainer | UF-09 → CI, user page N/A | P0-01/02/04a. Metadata aur rules ki tasdeeq. Release owner ke paas. Naye pack ki release P0 ka hissa nahi. |

### Har business rule ka pata

| Qaida | Architecture aur unit | Jaanch ya missing case |
|---|---|---|
| BR-01 | A1 104–108, P0-02 | Missing XSD, zero ya kam sheets, partial fatal aur failed stylesheet par 3. R 24 ka mukammal verdict milaan akela kaafi nahi. |
| BR-02 | A1 55–61, A2 79–85, P0-02 | R 37–38 mein type aur version. Har baahar ke profile ka naam aur invoice upload na hone ki jaanch bhi chahiye. |
| BR-03 | A1 89, 111–115, P0-02 | R 33–36. Missing cache mein check ka network bilkul band aur exit 5 ka test. |
| BR-04 | A1 117–122, A4 36, P0-02 | R 26–32, 38. Missing argument, unreadable folder aur mixed inputs jorein. |
| BR-05 | A1 91–108, P0-02 | R 21 mein 0/1. Schema-only error, unknown flag aur sirf warning ke cases alag. |
| BR-06 | A1 134, A4 41, P0-02 | R 22 mein do combinations. Input ki tarteeb badal kar bhi exit aur summary ka milaan. |
| BR-07 | A2 54, 87–116, P0-04/04a | R 15–16. Unknown ID par asal mehfooz text, koi ghara hua fix nahi. Duplicate ID aur ghalat profile ki wazahat qabool na ho. |
| BR-08 | A2 13–22, A5 10, P0-02 | Report ka poora hash aur text ke 12 characters milein. Startup failure P0G-03/05. |
| BR-09 | A3 18–36, P0-02/03 | R 39. Short values, path, doosri encoding aur raw error ka imtehan baqi. |
| BR-10 | A3 38–43, P0-03 | Disk guard aur panic output. Invoice aur jaiz rules cache writes alag jaanchein. |
| BR-11 | A4 22, 36, P0-02 | R 38 anjaan profile dekhta hai. Missing flag ka test bhi laazmi. |
| BR-12 | A2 62–85, A3 45–49, P0-02 | Manifest, version aur file hash ka farq P0G-03. Har mismatch par 5 aur zero checked documents. |

### Error codes aur nateeje

A2 59 ke **12** naam neeche hain. Jahan mapping docs mein adhoori hai wahan yeh tajweez hai. **Claude** A2/A4 mein darj kare. **Codex** P0-02 mein har naam ka kam az kam ek test rakhe.

| Exit | Code ya verdict | Kahan test likha hai aur kya baqi hai |
|---|---|---|
| 0 | PASS, warnings, kamyab fetch/list | R 21. List ka JSON aur pehle se ready cache ka test baqi. |
| 1 | FAIL, fatal ya XSD | R 21 ek fatal. XSD-only aur multiple findings ka test baqi. |
| 2 | NOT_XML, TOO_LARGE, TOO_DEEP | R 26–29. Encoding, DOCTYPE aur exact boundary ka nateeja tay ho. |
| 2 | READ_FAILED, BAD_ARGUMENT, EMPTY_INPUT | R 31–32, 38 mein rawayya hai. Naam, stdin, missing flag aur run-level JSON ki jagah jorein. |
| 3 | ENGINE_FAILED, INCOMPLETE | R 22 ka batch sample hai. Asal engine failure aur partial report mein `not_run` aur error dono ka farq likhein. |
| 4 | NOT_SUPPORTED | R 37–38. Known unsupported type aur version ko anjaan spelling se alag rakhein. |
| 5 | RULES_MISSING, RULES_MISMATCH, RULES_CORRUPT, FETCH_FAILED | A2 55 aur R 33–36. Missing, version/pin mismatch, cached damage aur transfer failure ki alag shart dein. Load se pehle 5 aaye to batch ka verdict ghara na jaye. |

### R 25–40 ki poori Break-It fehrist

| Roadmap ki line | Kharabi ka imtehan | Nateeja aur khaali jagah |
|---|---|---|
| 26 | 25 MiB | 2 TOO_LARGE. File aur stdin ki dono hadain. |
| 27 | Non-UTF-8, BOM, UTF-16 | “Parhe ya 2” do imkaan hain. Har encoding ki policy masking se milayein. |
| 28 | DOCTYPE, XXE, entity expansion | 2 aur koi baahri access nahi. A1 ki 3 mapping P0G-04 mein. |
| 29 | 300 levels | 2 TOO_DEEP. 256/257 ka farq bhi. |
| 30 | Symlink aur loop | Follow na ho. Agar link hi bachein to empty input aur seedhe path ka qaida tay ho. |
| 31 | File darmiyan mein mit jaye | 2 READ_FAILED aur baqi files chalein. |
| 32 | Khaali folder | 2 EMPTY_INPUT. Saath valid file ho to uski ginti bhi dikhayein. |
| 33 | Cache kharab ya hash ghalat | 5. RULES_CORRUPT aur RULES_MISMATCH ki sarhad likhein. |
| 34 | Offline fetch | Missing aur ready cache ke alag expected results P0G-07. |
| 35 | Do fetch saath | Aakhri cache valid ho. Dono commands ke exit aur retry ka qaida baqi. |
| 36 | Fetch beech mein band | Naye aur repair cases alag. Agla list aadhe pack ko ready na kahe. |
| 37 | CreditNote, CII, anjaan root | 4. Har ek ki alag file aur namespace case. |
| 38 | Peppol 3.1.0 aur xyz | 4 aur 2. Cache missing ke saath bhi test. |
| 39–40 | Privacy aur samples | Farzi values, panic, output aur temp/cache checks. Official files commit na hon. |

## Console, hadain aur aakhri jaanch

- **Console** — Engineering Rules `0.2.11` ka commit `08520ee` dekha. Security, Testing aur Observability mein pinned Actions, minimum permissions, dependency checks, critical rules, kam az kam paanch write-flow tests aur logs mein personal data ki manaahi mutalliq hain. Cache likhne ke liye R 33–36 ke chaar cases mein missing local source aur write permission failure jorein. P0-05 mein CI report save na ho sake to job ka nateeja bhi tay ho. Console Large Project Rules ke Document Status, ADR, handoff, roadmap aur approval waale hisse P0G-11/15/17 mein hain.
- **Pichli GF-01–10** — Support table, Java ship na karna, exit range, J6–8 aur P0 ka daaira darj hain. GF-02 ka amli saboot, GF-04 ki masking ki had, GF-05 notices aur GF-06 run errors upar dobara pakre. Compare, poora install aur support report Phase 1 ke kaam hain. GF-10 mein P0 ke taqreeban 20 aur V1 ke tamam fatal rules alag rakhein.
- **Kaam ka silsila** — Claude docs apni branch par, Codex review aur development mein merge. `0.0.6` aur `0.0.7` ki commits aur tags verify kiye. `0.0.8` sirf yeh report, status aur handoff hai. Agla version agla khaali patch hoga. Production mein Docs, AGENTS aur andarooni workflow docs nahi. Executable CI workflow ka production faisla Release phase mein owner karega.
- **Teen dafa jaanch** — Pehle role se test, phir source aur data se wapas output, phir maintainer, CI, licenses aur pilot se wapas units dekhe. Teesri dafa koi naya Blocker ya Important nahi mila. Lessons L1–L27 mein se format, dependency, phase, test evidence, waqt aur dono agents ke darmiyan kaam ki taqseem se mutalliq sawal lagaye. Dohrane ke qabil seekh yeh hai ke ek rule ki kamyabi aur poori file ki kamyabi ka hisaab alag rakhein.
- **N/A** — CLI ke liye canvas, mobile store, login, database, live server aur production deploy P0 mein nahi. **Not run** — Build, Cargo checks, benchmark, privacy test, conformance, live fetch aur asli invoices. P0-00 sirf docs ka kaam hai. Project mein abhi Cargo workspace nahi. Claude ke run ko Codex ka test na samjhein.

## Owner ke liye aakhri khulasa

**Abhi code shuru na karein.** Claude pehle P0G-01 se P0G-05 ke paanch faisle docs mein saaf kare. Pehle se manzoor qaida badalta ho to owner faisla kare. P0G-06 se P0G-15 ki zimmedari aur unit roadmap mein aayein. Codex durustiyon ka dobara milaan kare. Uske baad owner ki alag haan par P0-01 shuru ho. Pehla amli saboot exact Rust package se Peppol 3.0.22 fetch aur offline load hai. Is waqt apna engine likhne ya Java ship karne ki koi nayi wajah nahi mili.
