Document Status: In Use (2026-12-17)

# InvoiceSpan

**2026-12-25 · Console ke rules ab skills mein** — Owner ka faisla. `AGENTS.md` ke pate badle: Console ka `rules/` folder ab nahin, wahi qaide `project-workflow`, `github-workflow` aur `engineering-standards` skills mein hain. Teen gates: `design-gate`, `build-gate`, `release-check`. App ka code nahin badla. Purani docs mein purana pata mile to Console `AGENTS.md` ka "Purane pate" dekho.

**2026-12-23 · Claude, `0.3.5` packages sirf release par** — Owner ki haan. `release-build` ab sirf `release:` se shuru hone wale commit ke tag par chalta hai. **Agli release ka commit lazman `release: ... (vX.Y.Z)` ho**, warna packages nahin banenge.

**2026-12-23 · Claude, `0.3.4` CI ka cache** — Teen jobs rules ki mehfooz copy lete hain ([01](../architecture/01-system-architecture.md)); `fetch-smoke` asal download hi karta hai, is liye Maven ka 429 wahan ab bhi aa sakta hai (tab job dobara chalao).

**2026-12-23 · Claude, AI tool ka naam** — Owner ka qaida: code, comments aur public files mein kisi AI tool ko likhne wala nahin batana (Console `rules/github-rules.md`).
- **Mila:** `rules-pack/` ki 12 files ke note mein "Written by Claude" (14 lines); `production` aur `0.3.0` ke program mein bhi. Commits aur tags `production` par saaf.
- **Tay:** owner ne kaha yeh files abhi waisi hi rahen. Agli release se pehle owner se poochna.

**2026-12-23 · Claude, `0.3.0` public** — Owner ki haan ("Haan, publish karein") par `production` push hua, GitHub release publish hui aur website lagi ([phase-03](../roadmap/phase-03-release-tayyari.md#qadam-ba-qadam)).
- **Jaancha:** public link se Apple Silicon package: SHA-256, `rules update`, ek pass, ek fail. Paanchon archives public hain.
- **Website:** asal domain live; Cloudflare ki analytics script sirf is host par band ki ([Deploy](../roadmap/phase-02-roadmap.md#deploy-w0-02)).
- **Us ke baad theek (`0.3.1`, sirf jaanch ka script aur docs; nayi release nahin):** `scripts/fetch_retry.py` ab tab bhi dobara koshish karta hai jab `rules update` ke ek se zyada downloads network par rukein (Maven Central ka 429 CI mein).
- **Agla:** status ki "Baqi" list; koi kaam chal nahin raha.

**2026-12-22 · Claude, `0.3.0`, pehli public release ki tayyari** — Owner ne release ke dason faisle manzoor kiye ("sab manzoor"), website `invoicespan.ahmedzia.cc` par, aur kaha ke publish ka button agent dabaye magar pehle un se pooche ([phase-03](../roadmap/phase-03-release-tayyari.md)).
- **Bana:** `release-build.yml` tag par jaanche hue archives ek din rakhta hai (raasta A); README mein download, SHA-256 aur Mac/Windows ki hidayat; website par security headers (`web/public/_headers`), `/privacy/` aur install page par download. Program ka code `0.2.7` wala hi hai.
- **Asal Mac par haath se (OrbStack se bahar, owner ki hidayat):** download, pass, fail, `--compare`, `--support-report`, net band, beech mein roki hui download: sab theek. Windows par haath se nahin hua, computer nahin.
- **Jaancha (OrbStack):** Rust ke fmt, clippy aur tests; web types, unit 73, bani files 11, audit 0, Chromium 49/49 (naya: pages asal security headers ke saath; font, script ya style rokne par fail hota dekha). Conformance, KoSIT, privacy, Firefox aur `cargo deny` CI par, push ke baad.
- **GitHub settings:** private security report chalu, Dependabot alerts chalu, topics, wiki band, `production` aur `development` par force push aur delete mana, tags badalna ya mitana mana.
- **Agla:** CI ke baad draft release, phir owner ki aakhri haan par: `production` ka push, "Publish release", website ka deploy, public link se test, Console ka khulasa.

**2026-12-22 · Claude, `0.2.7`, Codex ki dobara jaanch ka hal** — Codex (`0.2.6` par, repo se bahar): 28 band, 3 adhoore, 8 naye. Ab N01 se N08, R20 aur R27 theek; R05 owner ke faisle par ([phase-03](../roadmap/phase-03-release-tayyari.md#owner-se-chahiye) faisla 7).
- **N01 (Blocker):** `rules use` ki file mein har profile ka version jaancha jata hai (`core/src/selection.rs`), is liye kharab value agli file mein nahin jati. `rules list` kharab file par bhi rows dikhata hai.
- **N02:** `BR-CO-15` ki ghalat raqam ab 1,010.00. Misaalein `rules-pack/examples.json` mein; `scripts/v1_fixes.py` aathon ko UBL aur CII ki poori invoice mein official rules se jaanchta hai. **N03:** line amount ke 7 jumlon mein base quantity.
- **N04 se N08, R20:** signature ke official naam; `web.yml` ka trigger; `check_docs.py` production ki files ke links bhi dekhta hai; font sizes tokens mein; draft aur `contents: write` ka bayan; public docs ki safai.
- **R27:** naapa: chhapna muft hai, waqt engine ka hai aur ghaltiyon ki ginti ke square se barhta hai. Vendor ka code nahin badla; had [validation-evidence](../architecture/validation-evidence.md#hudood) mein.
- **Jaancha (OrbStack):** Rust ke tests, Peppol 683/683 aur 762/762, KoSIT muqabla, coverage, samples 48, contracts 143, privacy 123, support, rules 53, fixes 23 aur misaalein 16; web unit 73, bani files 10, audit 0, Chromium 47/47. Nayi jaanchein purani ghalti par fail hoti dekhi gayin. **Nahin chala yahan:** Firefox ke tests aur `cargo deny` (koi dependency nahin badli); CI push par chalayegi.
- **Agla:** owner ne push manzoor kiya; CI ke baad release ke faisle.

**2026-12-22 · Claude, `0.2.6`, Marigold ke rang** — Owner ne teen combinations mein se **Rang 1** (peela aur saaf kaala) chuna, light aur dark ([ADR-009](../decisions/ADR-009-web-ka-stack.md#tabdeeli-2026-12-22-marigold-ke-rang)). Sirf `design.tokens.json` ke rang badle. **Jaancha:** types, unit 73, bani hui files 10, npm audit 0; axe har qism ke 9 pages par, light aur dark, 1200 aur 360 px, 0 kharabi. **Nahin chala yahan:** poore Chromium tests (47) aur Rust ki dobara jaanch, network sust hone se; GitHub CI push par chalayegi. `0.2.5` ke saare GitHub checks aur paanchon builds pass, Apple Silicon bhi. Owner ne push manzoor kiya.

**2026-12-22 · Claude, `0.2.5`, website ka naya design** — Owner ne chaar namoonon mein se **Marigold** chuna; ab saare 740 pages par, light aur dark ([ADR-009](../decisions/ADR-009-web-ka-stack.md#tabdeeli-2026-12-22-design-marigold)). Rang aur font `design.tokens.json` mein. Naya: `BR-CO-10` se `BR-CO-17` par farzi raqam ki misaal (`web/src/lib/examples.ts`). Rules ka matn aur Rust ka code nahin badla.
- **Jaancha (OrbStack):** unit 73, bani hui files 10, npm audit 0, Chromium 47/47 (har page light aur dark, 320 px, 200% matn), Firefox 11/11 chune hue. Version badalne ke baad Rust ke fmt, clippy, tests aur `check_versions` bhi pass; conformance aur KoSIT dobara nahin chale (rules aur engine nahin badle). Owner ne push manzoor kiya; CI push ke baad. `0.2.4` ka Apple Silicon build GitHub par khaali Mac na milne se do dafa cancel hua, `0.2.5` par dekhna hai.
- **Agla:** Codex: [dobara jaanch ki brief](../briefs/codex-dobara-jaanch-2026-12-22.md); findings Claude theek karega. Phir owner ke release wale faisle.

**2026-12-22 · Claude, `0.2.4`, Codex ki jaanch ka hal** — Codex ki poori jaanch (repo se bahar, 31 findings: 6 Blocker, 21 Important, 4 Minor) mein se code, wazahat, web, tests aur docs wali sab theek: R01–R04, R06–R21, R23, R25–R31. Khulasa [CHANGELOG](../../CHANGELOG.md), daawon ka saboot aur hudood [validation-evidence](../architecture/validation-evidence.md).
- **Release wale teen (R05, R22, R24):** tayyari ho gayi, faisla owner ka: [phase-03](../roadmap/phase-03-release-tayyari.md#owner-se-chahiye) faisle 5, 7, 8, 9. GitHub par private security report aur immutable releases dono abhi band hain; koi setting nahin badli.
- **Naya:** `scripts/v1_fixes.py`, `v1_names.py`, `check_docs.py`; `rules-pack/contract-cases.toml`; wazahat mein `active = false` (28 rules); `SECURITY.md`, `CONTRIBUTING.md`, `CHANGELOG.md`, issue form.
- **Public docs** ab `briefs/`, `reports/`, `repo-map/` ka link nahin dete, is liye woh folders jab chahein private ho sakte hain.
- **Jaancha (local, OrbStack):** Rust ke saare tests, Peppol ke dono versions (ghalat pass, ghalat reject 0), KoSIT se 5,572 cases, contracts 143, privacy 123, support 30, `rules` 50, fetch 10, coverage, 20 fixes; web Chromium 47/47, Firefox 17/17. **Nahin chala yahan:** macOS aur Windows binaries, CI ka asal run (push ke baad).
- **Agla:** owner ke release wale faisle, phir phase-03 ka hissa B.

**2026-12-22 · Claude, `0.2.3`** — Owner ke faisle: (1) commit, tag aur PR par ab sirf owner ka naam aur GitHub account; kisi tool ki `Co-Authored-By` line nahin. Qaida Console GitHub Rules aur is repo ki `AGENTS.md` mein. Purane commits waise hi, force push nahin. (2) Rabta wali companies ki list is public repo se hata di; private Console mein hai. Rust aur web ka code nahin badla. **Agla:** Codex ka poora review, phir findings Claude theek karega.

**2026-12-22 · Claude, sab kuch `development` mein** — Owner ke kehne par CLI V1 (`0.1.0`, `1850718`) aur wazahat pages (`0.2.0`, `8437ed4`) `development` mein merge, Codex ki jaanch se pehle. Ab GitHub par bhi sirf do branches: `production` (default, abhi khaali; logon ko yahi nazar aati hai) aur `development` ([ADR-011](../decisions/ADR-011-do-branches.md)). Mile hue code ka `core/`, `cli/`, `rules-pack/`, `vendor/`, `scripts/` aur `web/` branches se bilkul wahi hai. **Agla:** Codex `development` par dono briefs chalaye: [CLI](../briefs/codex-cli-v1-review-2026-12-22.md) aur [pages](../briefs/codex-w0-review-2026-12-22.md); findings Claude theek karega. **GitHub par (`0.2.2`, `2c2ace6`):** [CI](https://github.com/hafizahmedzia/invoicespan/actions/runs/51084826263), [Web](https://github.com/hafizahmedzia/invoicespan/actions/runs/51084826262) aur [Release build](https://github.com/hafizahmedzia/invoicespan/actions/runs/51084830659) ki 12/12 jobs pass; Windows aur macOS Intel par asal run pehli dafa yahin. **Phir:** [release ki tayyari](../roadmap/phase-03-release-tayyari.md) ke owner ke faisle, release. Neeche jahan `claude/cli-v1` ya `claude/w0-wazahat-pages` likha hai woh merge se pehle ka record hai.

Aakhri update 2026-12-17, Codex · `0.0.28`. Phase 0 ka prototype mukammal hai. Claude ki docs [0.0.27 mein merge huin](https://github.com/hafizahmedzia/invoicespan/commit/b304729e1f3e0d3b08c3ee34bcd20406084df695). [CI ki paanchon jobs](https://github.com/hafizahmedzia/invoicespan/actions/runs/50083828461) pass hain. [P0X-06 se P0X-17](../reports/codex-p0-build-2026-12-17.md#findings) ke 12 hal code se dobara milaye aur band kiye.

Phases ab [ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md) ke mutabiq hain (0 P0, 1 CLI V1, 2 W0, 3 Release, 4 W1 Deferred, 5 Hosted API Deferred).

[Maujooda haalat](status.md#maujooda-faisle) aur [roadmap](../roadmap/master-roadmap.md) dekhein.

2026-12-17 par README aur GitHub Actions ki misaal dono `0.0.27` install karte the (ab `0.1.0`). Dono tags par README ki 5/5 commands alag saaf containers mein jaanchi gayin. `0.0.27` chuna kyunke rules ghayab hon to JSON mein bhi fetch ki command milti hai.

## Pichla record

Aakhri update 2026-12-17, Codex. [P0-06 · 0.0.25](../reports/codex-p0-build-2026-12-17.md). 0.0.24 ki paanch jobs pass. Audit mein 0 Blocker, 5 hal aur P0X-06–17 Claude ke liye. [5406a33 ki CI](https://github.com/hafizahmedzia/invoicespan/actions/runs/50079523988) pehli koshish mein 5/5 pass. Tests 1–8 aur Break-It ki 17/17 rows local aur CI par jaanchi gayin. Phase 0 ka technical prototype mukammal hai. License, demand aur #57 Pending. Bahari pilot ruka hai.

Aakhri update 2026-12-17, Codex. [P0-05 · 0.0.24](../reports/codex-p0-build-2026-12-17.md). 0.0.23 ki paanch jobs pass. Farzi samples 24/24, saaf install aur README 5/5 pass. CI misaal ka folder 2 pass, 22 fail hai.

Aakhri update 2026-12-17, Codex. [P0-04 · 0.0.23](../reports/codex-p0-build-2026-12-17.md). P0-03a ki chaar CI jobs pass. Loader, JSON, text aur coverage mein 22 IDs aur 43 BT/BG links local pass. Claude ki files wahi hain.

Aakhri update 2026-12-17, Codex. [P0-03a · 0.0.22](../reports/codex-p0-build-2026-12-17.md). Fetch ki mehfooz wajah aur sirf network par dobara koshish tayyar. Local checks pass. Dono pichle tags ki CI hari.

Aakhri update 2026-12-17, Codex. Claude ka P0-04a aur annotated tag `0.0.20` GitHub par `8ffc56b` se mile. Owner ke kehne par OrbStack ka qaida aur demand shortlist dono wapas jore. Milaap ka version `0.0.21` hai. Is ke CI ke baad P0-03a se shuru karna hai. Bahari rabta nahin karna.

Aakhri update 2026-12-15, Claude. P0-04a ka pehla round: `rules-pack/explanations/peppol-3.0.22.toml` aur `bt-map/peppol-3.0.22.toml` mein 22 fatal rules (18 mutation run se, 4 German DE se DE). Har ID official 3.0.22 Schematron aur engine ki compiled XSLT mein `fatal` mili; BT sirf syntax binding ya rule ke message se ([report](../reports/claude-p0-04a-explanations-2026-12-15.md)). 02 mein wazahat aur BT map ka contract pakka. Owner ki hidayat par Codex ke liye Phase 0 ka baqi kaam ek [brief](../briefs/codex-p0-final-2026-12-15.md) mein.

### Milaap se pehle ki haalat

**2026-12-16 · Claude, test ki jagah ka rule** — Owner ka faisla: har test aur build pehle OrbStack container mein; jo wahan na chale woh owner ko bata kar. Copies, build cache aur test data agent ke `~/Documents/<tool>/` folder mein; data volume ya database mitane se pehle owner se poocho. `AGENTS.md` mein pointer line lagi (commit nahin hui). Poora rule Console `0.2.12` → "Test, Build Aur Disk".

Public Large project, kaam `development` par. P0-00f (`0.0.14`) mein 0 findings. `0.0.15` mein ADR-005, labels `Approved`, roadmap, brief aur OpenPeppol email ka draft. Product design Approved, ADR-004 D-01–08 Agreed, ADR-005 Accepted, P0 ki PRD aur architecture Draft. CLI mein file, folder aur stdin ki jaanch hai. Masked report mein file ki pehchan `#n` hai. Asal raasta sirf `--show-values` ki ijazat par aata hai. Wazahat aur BT map baad mein aayenge.

### Pichla qadam (mukammal)

`0.0.21` ki jaanch ke baad Codex [aakhri P0 brief](../briefs/codex-p0-final-2026-12-15.md) par chale. Pehle round ke jawabon ka intezar hai. Batch A ka rabta manzoor nahin hua.

### Pichli hidayaat ka record (15 December)

Claude ke qadam 1 ka merge aur tag ho chuke hain.

1. Codex Claude ki branch `claude/project-thread-opm4uw` ko `development` mein fast-forward merge kare aur agla khaali tag lagaye.
2. Codex [aakhri P0 brief](../briefs/codex-p0-final-2026-12-15.md) goal mode mein chalaye: P0-03a, P0-04, P0-05, P0-06.
3. Demand test ke liye teamon ke jawabon ka intezar hai.

Doosri local entry

1. Codex [GitHub](https://github.com/hafizahmedzia/invoicespan/commits/0.0.19/) par `checks`, `fetch-smoke`, `conformance` aur `privacy` ki tasdeeq kare.
2. Demand test ke pehle round ke jawabon ka intezar hai. Doosre round ke Batch A ki 10 teamon ki shortlist tayyar hai. Sirf manzoor teamon ko ek ek paigham bhejna hai. Batch B us ke baad.

## Phase 2 · W0

Aakhri update 2026-12-22, Claude · branch `claude/w0-wazahat-pages`, version aur tag merge par.

- **Hua:** W0-01. Har wazahat wale rule ID ka static page, search, install guide, 404, checks aur `.github/workflows/web.yml`. Is branch ke data par 22 pages. Container mein saare checks pass ([report](../reports/claude-w0-wazahat-pages-2026-12-22.md)).
- **CLI V1 ke data ke liye tayyar:** `claude/cli-v1` `6b920ac` ke saath mila kar (bina merge, alag test folder mein) 737 pages bane aur saare checks pass: 1,597 UBL aur 736 CII wazahatein, har fix par format ka label ([tafseel](../reports/claude-w0-wazahat-pages-2026-12-22.md#daur-2-cli-v1-ka-poora-data)).
- **Tay hua (owner, 2026-12-22):** rang Textmarker, font Atkinson Hyperlegible, layout, packages, aur React/Tailwind/shadcn/ESLint ke baghair ([ADR-009](../decisions/ADR-009-web-ka-stack.md)).
- **Baqi:** [Codex ki jaanch](../briefs/codex-w0-review-2026-12-22.md), phir merge. Us ke baad W0-02: public deploy owner ki alag haan se, aur us se pehle [roadmap](../roadmap/phase-02-roadmap.md#gap-finder) ke G-01 se G-04.
- **CLI session ke liye:** `rules-pack/` ki TOML ya README ki `ispan` commands badlein to `web/` ke checks bhi chalao. Naya format ya folder aaye to pehle `web/src/lib/rules.ts` ke `SYNTAXES` mein.

## Faisle Baqi

- Web checker ka license Pending hai. W0 ke pages mein sirf apna Apache-2.0 matn istemal hoga.
- Peppol 3.1.0: `einvoice-validator` mein `format-integer()`; upstream [issue #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) post ho chuka, jawab ka intezar (ya hamara patch); 22 Feb 2027 se pehle.
- XRechnung 3.0.2, EN16931, CII aur Credit Note ka engine test (KoSIT site test machine se band thi; owner ki machine par).
- Demand test ki baat-cheet ki tareekhein teamon ke jawab par tay hongi.
- `production` mein `.github/workflows/` jaye ya nahin (Release phase).
- OpenPeppol ki license wazahat ka intezar hai. Bahari pilot jawab tak ruka rahega.
- Console mein `projects/invoicespan.md` banana.

## Tay Ho Chuka

- 2026-12-22, owner. `development` poori history aur version tags samet GitHub par jaye. `Docs/` ka sawal khula hai, faisla `Pending`. Owner ka rujhan: architecture, decisions, PRD aur roadmap public rahen; briefs, reports aur repo-map (handoff samet) baad mein public repo se bahar. Codex ki mukammal jaanch pehle; us ki report repo mein nahin, `~/Documents/Codex/invoicespan-review/` mein.
- 2026-12-22, owner. Sirf do branches, `development` aur `production`; default `production`, kaam `development` par; baqi sab hata di gayin (`staging`, 4 `claude/project-thread-*`, `claude/cli-v1`, `claude/w0-wazahat-pages`). Codex ki jaanch merge ke baad `development` par, aur us ki findings Claude theek karega (ADR-011).
- 2026-12-22, owner. CLI V1 poora bane, kisi jawab ka intezar nahin. ZUGFeRD PDF, SARIF, German aur crates.io baad mein. Public release OpenPeppol ke license jawab ka intezar nahin karti ("Haan, release karein"; ADR-010 B); is se W0 ka G-01 (install page) bhi band. Un ki files repo ya binary mein phir bhi nahin.
- 2026-12-17, owner. [ADR-006](../decisions/ADR-006-phase-3-hatana.md) manzoor. Phase 2 mein W0 ki manzoori sirf banane ke liye hai. Public karna alag faisla hai.
- 2026-12-15, owner. Demand test round 2 mein Germany se 7, Slovakia se 4, Belgium se 6 aur 3 open-source teams. Dono batches par rabtay se pehle alag manzoori. Pehle round ke 8 candidates dobara shamil nahin honge.
- 2026-12-15, owner. 8 candidates ki shortlist se pehli 6 teamon ko ek ek research paigham bhejne ki manzoori di.
- 2026-12-14, owner. "Sub manzoor p0 approved": saaton sawal Claude ki tajweez ke mutabiq aur "P0 Build Approved" ([ADR-005](../decisions/ADR-005-p0-owner-faisle.md)). `--show-values` sirf terminal; had 20 MiB = 20,971,520 bytes; sirf UTF-8, DOCTYPE mana; rules ki pehchan engine se; demand test build ke saath, rabta aur tareekhein owner; OpenPeppol license wazahat pilot se pehle, email owner bhejenge; masked mode mein file ka naam nahin, `#n`.
- 2026-12-14, owner. ADR-004 ke D-01–D-08 "P0 Architecture Agreed" (Engineering Rules Locked, Console 0.2.11). Codex abhi code shuru nahin karega; pehle P0-00 poore docs par gap-finder.
- 2026-12-14, owner. Peppol 3.1.0 ka upstream [issue #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) apne account se post kiya.
- 2026-12-14, owner. "Product Design Approved" aur demand prototype (P0) banane ki ijazat ("Dono approved"). ADR-003 ke defaults (UNSUPPORTED, exit codes 0–5, masking) isi ke saath manzoor.
- 2026-12-14, owner. Product design ke sawal 1–9 manzoor: pehla user German ERP/billing developers; V1 English, German baad mein; sirf fix ka ishara; invoices kabhi save nahin; pehle 30 din ka demand test; muft services ki tarjeeh (baad ka faisla ADR-006 mein hai); issues shuru se, PRs Phase 1 ke baad; risk Medium; doosre mulk baad mein.
- 2026-12-14, owner. Engine: core mein slot, V1 mein `einvoice-validator`, Java sirf testing mein. [ADR-003](../decisions/ADR-003-v1-hadein.md) ke baad fallback ki jagah `UNSUPPORTED`. Apna engine baad mein.

- 2026-12-14, owner. Public Large repo. Kaam `development` par, test `staging` par aur live `production` par. Production deploy sirf owner karega.
- 2026-12-14, owner. Documentation ka sara kaam Claude ka, code ka sara kaam Codex ka. CLI command `ispan`.
- 2026-12-14, owner. Poora project abhi design hoga, build phases mein. Phase 1: core library, `ispan` CLI, rules pack. Web ke liye Astro aur Cloudflare Pages. Baad ki tarteeb ADR-006 mein tay hui. Database aur mobile layer nahin.
- 2026-12-14, owner. Sab open source; root license Apache-2.0 ([ADR-001](../decisions/ADR-001-public-open-source.md)).
- 2026-12-14, owner. Ek hi public repo, teen branches. Saara kaam aur docs `development` par; docs public hain aur owner ne yeh maana. `production` mein sirf code, `README.md`, `LICENSE` aur zaroori public files; `Docs/` aur workflow files kabhi nahin. Project mukammal hone par docs alag private repo mein le jaane ka faisla tab.
- 2026-12-14, owner. Claude apni alag branch par push karta hai; Codex use `development` mein merge karta hai.

## Phase 1 · CLI V1

Claude, 2026-12-22, branch `claude/cli-v1` (`development` ke `53883a1` se). Version aur tag merge par.

- **Tay ho chuka (owner, 2026-12-22, chat):** CLI V1 aur wazahat pages abhi, do alag Claude sessions mein, demand test ka intezar kiye baghair. Is kaam ka code Claude likhta hai, Codex merge se pehle jaanchta hai. PRD aur architecture ke lock maaf nahin hue.
- **Kya hua:** [engine test](../reports/claude-engine-test-v1-2026-12-22.md) (Credit Note, XRechnung 3.0.2, EN16931, Peppol 3.1.0; 35,347 files, ghalat PASS 0, ghalat reject 0). [Phase-01 roadmap](../roadmap/phase-01-roadmap.md), PRD aur architecture ka V1 hissa, [ADR-008](../decisions/ADR-008-cli-v1.md), [gap-finder](../reports/gap-finder-architecture-2026-12-22.md). Us qadam par repo ka code nahin badla.
- **Checks:** engine ka patch repo ki alag copy mein: fmt, clippy, tests aur `cargo deny` pass; `cargo install --git` chala. Asal branch par sirf tests aur `check_versions.py` chale; conformance job aur gitleaks abhi nahin.
- **Lock (owner, 2026-12-22, chat: "Manzoor, lock karo"):** ADR-008 ke chaaron faisle, "Product Baseline v1 — Locked", "Architecture Baseline v1 — Locked".
- **Commit (owner, 2026-12-22):** V1 ke har mukammal unit par `claude/cli-v1` par commit ki ijazat, dobara pooche baghair. Push, tag aur upstream PR alag haan se.
- **Code bana (2026-12-22):** V1-01 se V1-10 mukammal ([report](../reports/claude-cli-v1-2026-12-22.md)), har unit apne commit mein. Vendor patch, kai profiles aur JSON schema 1, Credit Note, XRechnung 3.0.2, Peppol 3.1.0 aur tareekh wala default, `--compare` / `--fail-on-next`, `rules update` / `rules use`. V1-08a, b aur c: Peppol 3.0.22, 3.1.0 aur XRechnung 3.0.2 ke har fatal rule ki wazahat aur BT map.
- **Aakhri checks (Linux container, sab pass):** fmt, clippy, tests 36, `cargo deny`, `check_versions.py`, `check_vendor.py`; conformance 3.0.22 (674 cases) aur 3.1.0 (711 cases), ghalat PASS, reject, darja aur adhoora 0; KoSIT validator se poora muqabla 1,395 files, farq 0; CLI contracts 119, samples 48/48, privacy 100, `v1_rules.py` 43; gitleaks saaf; `p0_coverage.py` 420 / 420, 548 / 548 aur 347 / 347, ulte namoone 10/10. Ab kisi bhi fatal finding ki wazahat na ho to coverage, contracts, conformance aur KoSIT wala muqabla fail hote hain.
- **V1-09 binaries:** `.github/workflows/release-build.yml` (haath se chalta hai, kuch upload nahin), `scripts/v1_package.py` (archive, 116 crates ke licenses, SHA-256) aur `scripts/v1_binary.py` (naye user ki tarah: fetch, update, use, 4 golden reports, 24 samples, compare, masking, rang; aur 2,105 rule messages mein se koi binary mein nahin). Yahan teen platforms par poora pass: Linux arm64, Linux x64 (Mac ke andar ki x64 naqal par), macOS Apple (seedha Mac par). Windows aur macOS Intel ka code aur tests sirf compile hue, chale nahin. Linux ki binary static (musl) hai: har distribution par chalti hai, 3,000 lines wali invoice par 0.47 s banam 0.42 s.
- **Windows par rang band:** purani Windows terminal rang ke codes ko kachra dikhati hai jab tak program use khud na badle; us ke liye unsafe code ya ek seedhi dependency (`anstream`, jo clap ke saath binary mein pehle se hai) chahiye. Lafz (`FATAL`, `WARN`) wahi hain. `05-ui-design-system.md` mein yeh farq likhna aur `anstream` ki ijazat owner ka faisla.
- **Nahin chala:** GitHub CI, macOS Intel, Windows (push chahiye; `release-build` haath se tabhi chalega jab file `development` mein ho); wazahaton ki kisi doosre se jaanch (Codex, brief mein).
- **Dhyan:** masking kabhi message ke andar rule ID ka hissa bhi chhupa deti hai (maslan `[BR-***-TMP-32]` jab country DE ho); `rule_id` field sahi rehta hai. Masking ke qaide nahin badle.
- **Naya daaira (owner, 2026-12-22, doosre session ke zariye; [ADR-010](../decisions/ADR-010-cli-v1-poora.md)):** support report, EN16931 akela aur CII wapas V1 mein (V1-11, V1-12, V1-13). Public release OpenPeppol ke jawab ka intezar nahin karegi; un ki koi file phir bhi repo ya binary mein nahin, aur unhon ne ijazat nahin di (jawab nahin aaya). Push, merge, tag, `production` aur release par owner ki aakhri haan alag.
- **V1-11 support report (bani):** `ispan check … --support-report`, text aur JSON. Sirf ginay hue fields (`core/src/support.rs`), chhota raasta `/Invoice/cac:TaxTotal[1]` (`core/src/location.rs`), rule ka paigham nahin. Test `scripts/v1_support.py` (20 cases; har field ginta hai, invoice ki har value dhoondta hai, har raasta asal XML mein kholta hai), privacy 111. Test ne ek asal kami pakri aur theek hui: XSD ki ghalti mein anjaane namespace ke element ka naam nikal raha tha, ab `*`.
- **V1-12 EN16931 akela (bana):** `--profile en16931` (CEN 1.3.16), KoSIT ke usi package se jo XRechnung laata hai; package ke scenarios ke baghair. `rules-pack/profiles.toml` ab **schema 3**: har profile ke andar `[[profile.rule_set]]`, har format ka apna. KoSIT validator se muqabla dono profiles par: 45 testsuite, 226 Schematron tests, 1,119 mutants, 5 doosre profile, aur CEN ke 923 unit tests; farq 0. Wazahat 281 / 281.
- **Apni pichli kami theek ki:** V1-08c mein `UBL-CR-646` ki wazahat reh gayi thi (CEN ki warning, jise XRechnung error banata hai). XRechnung ab 348 / 348, aur coverage ki jaanch aise rules khud dhoondti hai.
- **V1-13 CII (bana):** pehle [engine test](../reports/claude-engine-test-cii-2026-12-22.md): 17,443 files, ghalat PASS 0, ghalat reject 0, paanchon paimane poore. Ab `--profile xrechnung` aur `--profile en16931` CII file khud pehchan kar us ke rules chalate hain; `peppol` par CII `UNSUPPORTED` hi. KoSIT se muqabla: XRechnung CII 41 testsuite, 128 Schematron tests, 635 mutants; EN16931 par wahi aur CEN ki 15 misaalein; farq 0. Wazahat 401 / 401 aur 335 / 335, CII ke apne element naam ke saath (`rules-pack/explanations/cii/`, `bt-map/cii/`). Masking CII ke party, bank aur card wale poore dabbe par.
- **Text report ki jagah ab chhoti:** `/Invoice/cac:TaxTotal[1]`, jaisa locked design ka namoona dikhata hai; pehle engine ka lamba XPath aata tha. JSON mein koi farq nahin.
- **Apni doosri kami theek ki:** V1-12 mein likha tha ke CEN ke 923 unit tests chale. Asal mein 1,131 the: Invoice aur Credit Note folder ki ek jaise naam wali files ek doosre par likhi ja rahi thin. Ab sab 1,140 (9 CII samet) chalte hain, farq 0, aur naam takrayen to script ruk jati hai.
- **CI ki `privacy` job:** GitHub par fail hoti, kyunke woh sirf Peppol 3.0.22 fetch karti thi jab ke test ab XRechnung aur 3.1.0 bhi maangta hai. Ab `rules update`.
- **CI ki `coverage` job:** misaal ko GitHub ke tag `0.1.0` se install karti thi, jo merge se pehle hota hi nahin; har push fail hota. Ab usi checkout se install karti hai. Chhe jobs ke asal qadam ek naye Linux (arm64) container mein aam user se chala kar dekhe: sab pass. Sirf `cargo-deny` aur `gitleaks` ka install (x64 ki files) wahan nahin chala; dono jaanchein alag se pass. GitHub par pehla run ab bhi baqi.
- **Wazahat pages ke liye (merge se pehle zaroori):** (1) `web/src/lib/rules.ts` ka `RuleId` pattern chhote harf nahin maanta, is liye `xrechnung-3.0.2.toml` ke `BR-DE-23-a` aur `BR-DE-CVD-06-b` par un ka build fail hoga. (2) `explanations/` aur `bt-map/` mein nayi file `en16931-1.3.16.toml`; TOML ka format wahi (schema 1). (3) CII ki files `cii/` ke andar hain: loader sirf upar ki files parhta hai, is liye tootega nahin, magar CII ki wazahat pages par nahin aayegi. Laani ho to yaad rahe: `profile` aur `version` wahi hain jo UBL file mein, aur 280 rule IDs dono mein hain magar fix alag; `text.ts` sirf `cac:`/`cbc:` ko code dikhata hai, `ram:` ko nahin. (4) `profiles.toml` ka format badla hai (schema 3), magar `web/` use nahin parhta.
- **Release ki tayyari (sirf kaghaz):** [phase-03-release-tayyari](../roadmap/phase-03-release-tayyari.md): `production` ki 251 files ki list, license notices, version, 17 qadam, rollback, aur Production Checklist ka milaan. Files ki list se alag folder mein build aur tests pass. Abhi `Draft`; owner ke chhe faisle us ke shuru mein.
- **V1-09 aur V1-10 dobara (V1-13 ke baad):** binaries Linux arm64, x64 aur macOS Apple par pass, Windows aur macOS Intel compile; tests 42, contracts 140, privacy 123, support report 24, samples 48 / 48. Report, brief aur PRD naye daaire ke mutabiq.
- **Pages wali branch ke saath merge:** Git mein koi takrao nahin (2026-12-22, `9a590f4` aur `85aa896`), mile hue code par `check_versions.py`, `check_vendor.py` aur Rust tests pass. Pages ka apna build upar likhe `RuleId` masle ki wajah se tootega.
- **Baqi:** (1) Codex ki jaanch, [brief](../briefs/codex-cli-v1-review-2026-12-22.md); (2) owner ki haan se merge, version, tag (`0.1.0` README aur CI misaal mein likha hai) aur push; (3) GitHub CI aur `release-build` ka pehla run (macOS Intel, Windows); (4) release ki tayyari par owner ke faisle. Owner ke khule faisle report ke "Owner Ke Faisle" mein.
- **Safai:** mere containers aur `invoicespan-cache-cli-*` volumes hata diye. Dobara test ke liye container `rust:1.100.1-bookworm` image se; tareeqa `ci.yml` aur report mein.
- **Kaam jari (owner, 2026-12-22, doosre session ke zariye: "kam jari karwao"):** wazahatein chhoti batches mein, har batch ke baad TOML mukammal aur coverage pass.
- **Wazahat ki ginti (sab mukammal):** UBL: Peppol 3.0.22 **420**, 3.1.0 **548**, XRechnung **348**, EN16931 **281**. CII: XRechnung **401**, EN16931 **335**. Kul 2,333, har profile mein har lazmi rule.
- **Peppol 3.1.0 aur Yunan (`EL`):** 3.1.0 ka `BR-CO-09` Greek VAT prefix `EL` radd karta hai, jabke isi release ka `GR-R-003` `EL` hi maangta hai. Yani 2027-02-22 se `EL` wala har invoice `FAIL` hoga. Yeh Peppol ke release notes mein maani hui kami hai, hamara engine sahi chal raha hai (farzi invoice se dekha: 3.0.22 `PASS`, 3.1.0 `FAIL`). Wazahat mein yehi likha hai.
- **Wazahat, jo pakka nahin:** Greek number (`GR-R-001-1`, `-4`, `-6`, `-7`) ke hisson ke naam (branch, series, serial number) rule mein nahin likhe; Vertex ki public guide se liye, Yunani hukumat ki PDF nahin khuli (403). Kisi Greek jaankar se tasdeeq Pending.
- **Wazahat kaise banti hai:** asal matan `~/Documents/Claude/invoicespan-engine-test-2026-12-22/texts/` mein, wahan ka `scripts/build_texts.py` TOML likhta hai; repo mein sirf TOML. Jaanch `scripts/p0_coverage.py BASE` (har profile, official source se); matlab har rule ki shart ke saamne parh kar milaya.

## Kaam Baqi

- P0-04a doosra round (Claude): demand test hafta 1–2 ke asal masle dekh kar wazahat wali list badalna.
- Gap-finder ke baqi hisse: GF-07 compare ke option naam aur CI policy (Stage 7, `architect`, Codex); GF-08 install channels pakke (Roadmap); GF-10 wazahat wale fatal rules ki ginti (Stage 7; matn Claude, jorna Codex).
- Release se pehle privacy test aur license review (public binary mein kya jaye).
- Poori research reports repo se bahar rahein; sirf tasdeeq shuda nateeje aur sources product design mein.
- Pehli dafa `production` ke liye kaam ya prompt banate waqt "production mein docs nahin" wala qaida us mein likhna aur bheji jaane wali files ki list owner se manzoor karwana.

## Ho Chuka

- 2026-12-15, Claude. P0-04a pehla round: 22 rules ki wazahat aur BT map, 02 ka contract, 05 aur 01 ki mutabiq lines, roadmap mein P0-03a aur P0-06, Test 8 ki poori list, aur Codex ki [aakhri P0 brief](../briefs/codex-p0-final-2026-12-15.md). Mutation run `ispan` 0.0.19 par dobara chalaya (3,199 Invoice files, 1,874 fatal). Koi code nahin, OpenPeppol ki koi file repo mein nahin.

- 2026-12-15, Codex. `development` shuru mein `0.0.18` par GitHub se sync tha aur shortlist ki jaanch ke dauran code ka `0.0.19` aa gaya. Pehle round ka rabta record (ab private Console mein) parh kar 8 pehle candidates ko alag rakha. Batch A tayyar hai: Germany 4, Slovakia 2, Belgium 3 aur open-source 1. Paigham aur rabta record ki nayi entries owner ki haan ke baad.
- 2026-12-15, Codex. `0.0.18` ki teenon GitHub jobs pass huin aur development ka `c6aabff` tag se mila. P0-03 mein 18 stream aur CI combinations text aur JSON mein jaanche. Dono panic cases, disk guard aur 3 naye golden reports pass hue. Nayi dependency nahin lagi.

- 2026-12-15, Codex. `0.0.16` ka CI hara tha. `development` aur `0.0.17` ko `ae96fcf` par GitHub se milaya. P0-02 mein Rust 19/19, CLI 57/57, JSON golden 29/29 aur Break-It 17/17 pass hue. Koi nayi dependency ya official file repo mein nahin aayi.

- 2026-12-15, Codex. Workspace ki teen crates, toolchain, version aur license ki jaanch, Clippy aur CI tayyar kiye. Khaali cache se Peppol 3.0.22 ke rules banaye aur network band karke load kiye. OpenPeppol ki files repo se bahar rahin.

- 2026-12-15 ko owner ki hidayat par Gmail se OpenPeppol ko [license email](../briefs/owner-openpeppol-license-email-2026-12-14.md) ek baar bheji. Sent mein tasdeeq hui. Jawab ka intezar hai.
- 2026-12-15, Codex. `0.0.15` ka fast-forward merge aur annotated tag GitHub par `7aa232b` se milaya. [ADR-005](../decisions/ADR-005-p0-owner-faisle.md) ke saaton faisle aur P0 Build Approved darj hain.

- 2026-12-15, Codex. 8 German teams ke product sources aur rabtay ke raaste jaanche. Manzoor 6 teamon mein se 4 ko Gmail aur 2 ko form se research paigham bheje. Sab ki tasdeeq mili. Rabta record ab private Console mein.
- 2026-12-14, Claude. `0.0.15`: ADR-005 aur index, saat jagah labels `Approved` (architecture 02–04, PRD 01–04, `cli/AGENTS.md`), roadmap aur brief mein build ki ijazat, OpenPeppol email ka draft. Koi code nahin.
- 2026-12-14, Codex. P0-00f mein chaaron P0S hal band aur koi nayi P0T finding nahi mili. 0.0.12 se 0.0.13 ka farq, engine 0.4.0 ka source, JSON misaalein, hashes aur tests ki likhi hui shartein milayin. Koi code, build, engine run ya CI test nahi hua.
- 2026-12-14, Claude. P0-00e: P0S-01–04 ka hal (architecture 01, 02, 04, 05, roadmap, brief mein P0-00f); D6/D7 `INCOMPLETE` alag, `NOT_RUN` ka hash `null`, fetch ka network wada sirf usi file tak, panic tests P0-03 mein, `SHA-256` aur `reason` tay. Koi code ya engine run nahin.
- 2026-12-14, Codex. P0-00d mein P0R ke 4 hal band, 3 adhoore aur 0 ghalat mile. Claude ke teen ikhtilaf, 0.0.10 se 0.0.11 ka farq, 0.4.0 ka source, JSON misaalein, hashes aur Markdown jaanche. Koi code, Cargo, engine ya CI test nahi chalaya.
- 2026-12-14, Claude. P0-00c: P0R-01–07 ka hal (architecture 01–05, PRD 02–04, roadmap, brief mein P0-00d, `cli`/`core` AGENTS); file ka naam `#n`, rule test mein takmeel pehle, JSON ka ek jadwal aur `checks`, fetch ki asal haalatein, Candidate labels, P0-02/03 taqseem. Owner sawal 7 naya. Koi code ya engine run nahin.
- 2026-12-14, Codex. P0-00b mein 18 mein se 11 band, 6 adhoori aur 1 ka hal ghalat mila. 0.0.8 se 0.0.9 ka farq, crate 0.4.0 ka hash aur source, JSON misaalein aur Markdown dekhe. Koi code, engine run, Cargo check, pilot ya bahari rabta nahi hua.
- 2026-12-14, Claude. P0-00a: 18 findings ka hal (architecture 00–05, PRD 01–04, roadmap, Docs README, Document Status headers, brief mein P0-00b).
- 2026-12-14, Codex. `0.0.6`, `0.0.7` merge aur tag; P0-00 gap-finder report (`0.0.8`).
- 14 December 2026, Codex. `0.0.6` / `d05986f` aur `0.0.7` / `f8e8db2` ki GitHub par tasdeeq ki. P0-00 mein 5 Blocker, 10 Important aur 3 Minor mile. Published 0.4.0 mein fetch ka source dekha. Koi build, install ya engine test nahi chalaya. P0-00 mein kisi PRD, architecture ya ADR ka matn nahi badla.
- 2026-12-14, Claude. D-01–D-08 ki manzoori aur issue #57 ADR-002/004, engine report, AGENTS.md, roadmap aur status mein darj; Codex brief mein P0-00 ka scope poore docs tak aur code ki rok.
- 2026-12-14, Claude. Product design `Approved` darj; PRD 01–05 aur architecture 00–05 (P0 ki had tak), ADR-004, core/cli/rules-pack AGENTS.md, root AGENTS.md ke commands, master aur phase-00 roadmap, Docs README, repo-map aur Codex ki P0 build brief.
- 2026-12-14, Codex. `0.0.5` merge aur tag ki tasdeeq, links aur secrets ki jaanch. Pichli report ki unit ginti 678 aur 715 mili. Engine runs dobara nahi chalaye. Rule pack ke hashes aur amli tasdeeq ab P0G-03 aur P0G-06 mein hain.
- 2026-12-14, Claude. Gap-finder GF-01 se GF-10: support table, engine ke paimane, engine test report, ADR-003 (Java ship nahin, `UNSUPPORTED`, exit codes 0–5, data masking, licenses alag), compare qaida, J6–J8 aur R4, demand prototype, wazahat coverage; ADR-001/002 status notes aur AGENTS.md boundaries.
- 2026-12-14, Codex. `0.0.2`–`0.0.4` merge aur tags; product design par `gap-finder quick` (10 kamiyan).

- 2026-12-14, Claude. Product design mein owner ke 10 jawab, engine ka faisla, roles, safar, edge cases, V1/baad mein/nahin aur kamyabi; ADR-002 aur ADR index; AGENTS.md mein risk Medium. Promaris (8,357) aur hupe1980 (338) ke farq Gemini ke haq mein durust kiye.

- 2026-12-14, Claude. Codex aur Gemini ki reports ka muqabla; aham daaway sources khol kar jaanche (Peppol 3.1.0 ki tareekhein aur 6 fatal rules, teen Rust validators, §27 UStG, XRechnung versions, CEN license). Gemini ki Peppol tareekhein ghalat nikleen. `00-product-design.md` mein research hissa, engine ki tajweez, 30 din ka demand test aur owner ke 10 sawal.

- 2026-12-14, Claude. Root `AGENTS.md` (Console template se), Apache-2.0 `LICENSE`, ADR-001 (ek repo, production mein sirf code) aur ADR index, paanch layer folders, khaali `README.md`, `versions.lock.json` aur `design.tokens.json` (`{}`), `.github/workflows/`, `docker/` aur `scripts/` ke `.gitkeep`, aur research brief. Secrets scan chala. Code, CI workflow aur Console ki project file is tabdeeli mein nahin.
- 2026-12-14, Codex. GitHub se local clone, teenon branches ki tracking aur tag check kiye. Docs ka structure Console ke Large project rules se milaya aur secrets scan kiya.

### Pichle dono handoff (15 December)

Agla agent Codex hai: Claude ki branch merge kare, agla khaali tag, phir [aakhri P0 brief](../briefs/codex-p0-final-2026-12-15.md) goal mode mein.

Doosre demand round ke Batch A mein rabtay ke liye owner ki manzoori baqi hai. Codex `0.0.19` ki GitHub jaanch alag kaam mein kare. P0-04 shuru nahin ki.

Codex pehle milaap ka CI dekhe, phir P0-03a se aakhri brief jaari rakhe.

Codex 0.0.22 ki CI jaanch kar P0-04 kare.

Codex 0.0.23 ke paanch jobs ki tasdeeq ke baad P0-05 kare.

Codex 0.0.24 ki paanch jobs ke baad P0-06 ka audit kare.

## Agla qadam

Release ho chuki. Agla kaam owner chunenge; baqi cheezen [status](status.md) mein.
