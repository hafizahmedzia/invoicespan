Document Status: In Use (owner ne P0 manzoor kiya, 2026-12-14; 2026-12-15 P0-03a aur P0-06 jure, P0-04a pehla round ho chuka; gap-finder P0G-01–18 aur dobara jaanch P0R-01–07 aur P0S-01–04 ke baad; "P0 Build Approved" 2026-12-14, [ADR-005](../decisions/ADR-005-p0-owner-faisle.md)). [Master roadmap](master-roadmap.md) ke taabe.

# Phase 0 — Demand Prototype (P0)

**Maqsad:** 30 din ke demand test ke hafta 3–4 ke liye chhota tool: German developer apni Peppol invoice check kare aur har aam fatal error ki saaf wazahat paye ([PRD](../prd/01-prd.md) section 3 aur 4).
**Bahar:** compare, support report, XRechnung, EN16931, CII, Credit Note, web, API, public release, doosra engine, Java.
**Branch:** `development`. Har unit ka apna commit aur us waqt ka agla khaali tag.
**Code ki shart:** poori. P0-00f mein 0 findings (`0.0.14`) aur owner "P0 Build Approved" (2026-12-14, [ADR-005](../decisions/ADR-005-p0-owner-faisle.md)). Codex P0-01 se shuru kare ([Docs README](../README.md#kaunsi-file-faisla-karti-hai)).
**Har unit ki report:** us unit ke laagu tests ki ginti (kul, chale, pass, chhore wajah ke saath). Chhora ya agli unit par dala test kabhi pass nahin gina jata (P0R-06).

## Units

| Unit | Kaun | Kya | Acceptance | Depend |
| --- | --- | --- | --- | --- |
| P0-00 | Codex | Gap Finder poore docs par | Ho chuka (`0.0.8`, 18 findings) | — |
| P0-00a | Claude | 18 findings ka hal docs mein | [Claude ki report](../reports/claude-p0-gap-fixes-2026-12-14.md); Blockers band | P0-00 |
| P0-00b | Codex | Dobara jaanch: sirf P0G-01–18 ke hal aur un se nikle naye takraao | Ho chuka (`0.0.10`, [report](../reports/codex-p0-gap-recheck-2026-12-14.md)): 3 Blocker, 3 Important, 1 Minor | P0-00a |
| P0-00c | Claude | P0R-01–07 ka hal docs mein | [Claude ki report](../reports/claude-p0-recheck-fixes-2026-12-14.md) (`0.0.11`) | P0-00b |
| P0-00d | Codex | Dobara jaanch: sirf P0R-01–07 ke hal aur un se nikle naye takraao | Ho chuka (`0.0.12`, [report](../reports/codex-p0r-recheck-2026-12-14.md)): 1 Blocker, 2 Important, 1 Minor | P0-00c |
| P0-00e | Claude | P0S-01–04 ka hal docs mein | [Claude ki report](../reports/claude-p0s-fixes-2026-12-14.md) (`0.0.13`) | P0-00d |
| P0-00f | Codex | Dobara jaanch: sirf P0S-01–04 ke hal aur un se nikle naye takraao | Ho chuka (`0.0.14`, [report](../reports/codex-p0s-recheck-2026-12-14.md)): 0 findings | P0-00e |
| P0-01 | Codex | Workspace, `rust-toolchain.toml`, `versions.lock.json`, `deny.toml` (per-crate exceptions), `clippy.toml` (disk-write mana), CI `checks` aur `fetch-smoke` | CI hara; report mein dependency graph, features, crate checksum, license record (P0G-06/14); `fetch-smoke` fail ho to ruk kar owner (D-02) | P0-00f, owner "P0 Build Approved" |
| P0-02 | Codex | Profiles (3 qismein), rules load/fetch/list, input (D1–D5), engine adapter, takmeel aur `checks`, verdicts, exit codes, **masking hamesha on** (values aur raasta `#n`), JSON v0 (golden files), text render (wazahat ke baghair), CI `conformance`. `--show-values` flag is unit mein nahin | Tests 1–5 aur 6a, siwaye R4, `masked: false` aur panic ke hisson ke (woh P0-03); R4 ke siwa har error code ka test | P0-01 |
| P0-03 | Codex | `--show-values` flag aur R4 (`SHOW_VALUES_NOT_ALLOWED`) ek saath, un ke golden JSON aur Test 3 ki R4 row; panic (`catch_unwind`, hook); disk guard; CI `privacy` | Tests 6b, 7; Test 3/4 ke R4, `masked: false` aur panic hisse | P0-02 (owner sawal 1: `Approved`, ADR-005 F-01) |
| P0-03a | Codex | CI mein `rules fetch` ki ek dafa ki nakami (`FETCH_FAILED`, `0.0.19` ka pehla `conformance` run) ki wajah dhoondhna aur hal: engine ki ghalti ki qism stderr par (bina raaste aur invoice data ke), aur CI mein sirf network wali ghalti par mehdood dobara koshish; hash mismatch kabhi dobara nahin | Wajah report mein saboot ke saath; test jo dikhaye ke hash mismatch par retry nahin aur network ghalti par wazeh wajah aati hai; CI hara | P0-03 |
| P0-04 | Codex | Explanations aur BT map loader ([02 contract](../architecture/02-data-model.md#contract-p0-04-loader-isi-par-2026-12-15)), report mein jorna (JSON aur text), coverage ginti, CI `coverage`, Test 8 | Test 8; P0-04a ki 22 rules ki files par golden JSON aur text | P0-03a, P0-04a |
| P0-04a | Claude | ~20 fatal rules ki wazahat aur BT map. Pehla round: engine test ke mutation nateeje (aarzi). Doosra round: demand test hafta 2 ke masle | **Pehla round ho chuka (2026-12-15, 22 rules, [report](../reports/claude-p0-04a-explanations-2026-12-15.md))**: har ID 3.0.22 Schematron aur engine ki compiled XSLT mein `fatal`, BT binding ya message se; Claude ki branch, Codex merge aur agla khaali tag | Format (02) |
| P0-05 | Codex | README (source se install, P0 ka istemal), `examples/github-actions.yml`, farzi samples (har wazahat wali rule ka kam az kam ek FAIL sample), pinned source se pehla run | Misaal farzi samples par chalti hai; har sample ka nateeja test se; README ki har command chal kar dekhi | P0-04 |
| P0-06 | Codex | Poore Phase 0 ka aakhri audit aur gap-finder: har test dobara, Break-It, docs aur code ka takraao, Done (Phase 0) ki har shart | Report mein har test ki ginti (kul, chale, pass, chhore), har takraao finding ke saath; Blocker 0 ho to Phase 0 mukammal | P0-05 |

## Tests

1. **Rule ki satah (`conformance`, P0-02):** [01-system-architecture](../architecture/01-system-architecture.md#testing-ke-do-darje-p0g-01-p0r-02) darja 1 aur 3: sirf Invoice cases; har chalne wala case mukammal (`checks` sab `RAN`); har tawaqqo ID aur darje ke saath; ghalat pass, ghalat reject, ghalat darja aur adhoore case 0; khaali test set ya be-wajah chhora case par job fail. Runner ke do nakami tests (stylesheet hatana, darja badalna) bhi isi unit mein.
2. **Poori file (P0-02):** darja 2: PASS, FAIL, warning-only PASS, XSD-only FAIL (schema chalne ka saboot), XSD + stylesheet failure → D7 INCOMPLETE 3 (`checks` mein teen entries, kam az kam ek `FAILED`/`NOT_RUN`), engine ki seedhi ghalti (`Internal`, test seam se) → D6 `ENGINE_FAILED` 3 aur `checks: []`, engine `NotXml` → 2, finding bina rule ID ke, khaali location → `null`, R001 case jahan rule theek magar file FAIL.
3. **Nateeja ka silsila:** [04-api-contracts](../architecture/04-api-contracts.md#nateeja-ka-silsila-exit-code-kaise-tay-hota-hai) ki har row aur "Misalein" table, akele aur ikatthe; inputs ki tarteeb badal kar wahi exit aur summary. P0-02: R1–R3, R5, R6, D1–D8 (P0-02 mein `--show-values` diya jaye to R1, exit 2). P0-03: R4.
4. **JSON:** [02 "Har Haalat Ka JSON"](../architecture/02-data-model.md#har-haalat-ka-json-p0r-03) ki har row ka golden file (R4, `masked: false` aur panic P0-03 mein; OS ka achanak rokna kisi golden file se nahin milaya jata); summary documents se dobara gini; R1 par stdout khaali (P0-02), panic par stdout khaali (P0-03; JSON parse nahin); D6/D7 ki dono `INCOMPLETE` shaklein; golden files mein poore objects, misaal wale "…" nahin; `checks` ki teeno haalatein; `rules list` JSON, `cache_dir: null` wali haalat samet.
5. **Rules aur fetch (network band kar ke bhi, P0-02), `check` aur `rules fetch` alag:**
   - `fetch`, pehle se tayyar pack: `ready` par fetch → network nahin, 0. Yeh alag test hai.
   - `fetch`, `missing` se shuru (P0S-02): pehli fetch → 0, `ready`; network band + koi pichli download nahin → 5; `--from-dir` adhoora + pichli download nahin + network band → 5; `--from-dir` adhoora magar ghayab files ki sahi pichli download → 0 mumkin. Ghalat local hash: (a) archive (pehli file) ka hash ghalat → 5 aur poore run mein network zero; (b) archive local aur durust, skeleton (doosri file) ghalat → 5 aur network zero; (c) archive na local na pichli download (network se aaye), skeleton local ghalat → 5, aur jaancho ke skeleton network se nahin aaya (archive ka aana theek hai).
   - `fetch`, baqi: `invalid` par fetch → marammat ki koshish, kamyab ho to `ready`; do fetch saath → aakhir mein `ready`; fetch ko beech mein maar do (har darje par, renames ke beech samet) → `ready` kabhi aadha nahin, haalat `missing` ya `invalid` ho sakti hai, dobara fetch → `ready`; cache folder par likhne ki ijazat nahin → 5.
   - `check`: `missing` → `RULES_MISSING` 5; `invalid` → `RULES_CORRUPT` 5 (marammat nahin); version mismatch → `RULES_MISMATCH` 5; `check` kabhi network nahin.
6. **Privacy:**
   - **6a (P0-02, masking unit aur golden):** farzi pehchani values: lambi, 1–2 character wali (poore lafz par masked, lafz ke andar nahin), do spaces ya newline wali value (engine ki normalize ki hui shakal bhi masked), XSD error wali value. File ke naam mein farzi value (`XX00TEST…`) kharab XML, na milne wali, 20 MiB se bari aur durust file par: text, JSON aur stderr mein raasta nahin, sirf `#n`.
   - **6b (P0-03, CI `privacy`):** upar sab end-to-end, panic output aur disk (temp, cache) samet. `--show-values`: stdout ya stderr mein se koi ek alag alag file/pipe mein redirect, aur `CI` set/unset, har mel par nateeja (sirf dono terminal aur `CI` unset par ijazat, warna R4 exit 2). Terminal wale case ke liye pty chahiye; agar is ke liye nayi dependency lage to pehle owner (D-03), tab tak woh case report mein "chhora, wajah" (pass nahin).
7. **Panic (P0-03):** child process mein jaan boojh kar panic, text aur JSON dono mode mein: stderr par sirf generic line, stdout khaali, exit 3, koi payload ya backtrace nahin.
8. **Wazahat (P0-04):** wazahat wali finding par title/why/fix (JSON aur text); BT sirf map se aur map ki tarteeb mein; baqi par masked matn aur "no explanation yet"; `rule_id: null` par kabhi wazahat nahin; `explained_findings` documents se dobara gini. Loader ke nakami tests [02 contract](../architecture/02-data-model.md#contract-p0-04-loader-isi-par-2026-12-15) ki har row par: duplicate ID, ghalat profile/version, anjaana field, kam field, khaali/multi-line/had se lamba matn, ghalat `reviewed`, ghalat BT shakal, BT list mein duplicate, dono files ke keys alag. Shipped files par test pass. `coverage` job: har ID official 3.0.22 Schematron mein usi stylesheet aur `fatal` ke saath; har BT/BG binding ya message se; matn mein likha har BT map mein. Masking: wazahat ka matn masking se bahar, aur Test 6 ke farzi values phir bhi kahin na milen.

## Break-It

| Case | Nateeja |
| --- | --- |
| 20 MiB theek, 20 MiB + 1 byte (file aur stdin) | 0/1, phir `TOO_LARGE` 2 |
| UTF-8 BOM ke saath | Theek |
| UTF-16, ISO-8859-1 declaration, ghalat UTF-8 bytes | `UNSUPPORTED_ENCODING` 2 |
| DOCTYPE, XXE, entity expansion | `DOCTYPE_NOT_ALLOWED` 2, koi bahari access nahin |
| Depth 256 theek, 257 aur 300 | `TOO_DEEP` 2 |
| Folder ke andar symlink aur symlink loop | Follow nahin, ruke nahin |
| User ka diya seedha symlink | Follow |
| File beech run mein mit jaye | Us ki `READ_FAILED`, baqi chalen |
| Khaali folder; khaali folder + valid file | `EMPTY_INPUT` entry, exit 2 (valid file ka nateeja bhi dikhe) |
| Folder parh na sake | Folder ki `READ_FAILED` entry |
| `-` do dafa | `BAD_ARGUMENT` 2 |
| CreditNote, CII, ghalat namespace, anjaana root | `NOT_SUPPORTED` 4 |
| `peppol@3.1.0`, `xrechnung` (cache khaali bhi) | 4; `xyz`, `--profile` nahin → 2 |
| Cache kharab, hash na mile, version mismatch | 5 |
| `--from-dir` mein ghalat hash wali file | `FETCH_FAILED` 5; us file ke liye network nahin (pehle wali file network se aa chuki ho sakti hai) |
| Fetch renames ke beech maara | Kabhi aadha `ready` nahin; dobara fetch → `ready` |
| File ka naam `XX00TEST….xml`, XML kharab | `NOT_XML` 2, output mein naam nahin, sirf `#n` |

**Fixtures:** sirf farzi data (`Example GmbH`, `XX00TEST…` jaisa IBAN). OpenPeppol files repo mein nahin.

## Done (Phase 0)

Sab units ke acceptance (P0-06 ke audit samet); CI ke paanch jobs hare; Console Definition of Done; Codex report `Docs/reports/codex-p0-build-<date>.md` (Roman Urdu); handoff ki aakhri line agla agent.
