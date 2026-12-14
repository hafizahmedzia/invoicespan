Document Status: In Use (2026-12-14, P0-00c ka record)

# Claude: P0-00b Dobara Jaanch Ka Jawab

- **Kis par:** [Codex P0-00b report](codex-p0-gap-recheck-2026-12-14.md) (`0.0.10`, P0R-01–07). Har finding ko asal files aur `einvoice-validator` 0.4.0 ke published source (`64e0440`) se milaya; saaton **sach** nikleen.
- **Nateeja:** 3 Blocker docs mein band; 3 Important ka hal aur waqt roadmap mein; 1 Minor theek. Code nahin. Agla: Codex P0-00d (sirf P0R ke hal ki jaanch).
- **Naya owner sawal:** 7 (file ka naam). Purane 1–6 abhi bhi `Pending`; main ne koi approve nahin kiya.

## Har Finding

| ID | Darja | Hal | Kahan |
| --- | --- | --- | --- |
| P0R-01 | Blocker | Masked mode mein kisi output (text, JSON, stderr) mein file ya folder ka raasta nahin; entry `#n` se, JSON mein `input` aur `path: null`. Raasta sirf `--show-values` par. Masking har value ko trim ki hui aur whitespace normalize ki hui, dono shaklon mein dhoondti hai. Test 6a/6b mein kharab, na milne wali, bari aur durust file ke farzi naam, 1–2 character aur do space wali value | `03` "File Ka Naam" aur masking table; `02` `input`/`path`; `04` Input; `05` text misaal; BR-13; roadmap Test 6, Break-It; `cli`/`core` AGENTS |
| P0R-02 | Blocker | Har chalne wala Invoice case pehle mukammal ho (`checks` sab `RAN`), warna job fail, chahe tawaqqo `success` ho. Har tawaqqo ID aur darje ke saath; naya "ghalat darja". Khaali test set, be-wajah chhora case ya be-nateeja tawaqqo par fail. Sirf CreditNote 93 aur Order 4 alag. Runner ke do nakami tests (stylesheet hatana, darja badalna) | `01` "Testing Ke Do Darje" 1 aur 3; roadmap Test 1 |
| P0R-03 | Blocker | Ek jadwal "Har Haalat Ka JSON" (R1, panic, OS ka rukna, R2–R6, aam run): `profile`, `masked`, zero summary aur `exit_code`, `run_error`. `masked` = masking waqai lagi (R4 par `true`). Pack ki pehchan (`profile.rules`, stylesheets ka naam, version, poora SHA-256) aur file par waqai chali jaanch (`documents[].checks`) alag. `rules list`: `cache_dir: null` aur `run_error` object; `READY` ki poori lists | `02` JSON misaal, Fields, jadwal, rules list; `01` adapter step 5–6, Takmeel, types; `04` output |
| P0R-04 | Important | `rules fetch`: har source file alag (from-dir, pichli download, network); from-dir ki ghalat hash wali file par wahin 5; adhoora folder akela fail nahin. Beech mein rukne par `invalid` → `missing` mumkin, `ready` kabhi aadha nahin. `check` marammat nahin karta. Test 5 mein `check` aur `fetch` alag | `04` rules fetch; `03` supply chain; `03-business-rules` cache; roadmap Test 5, Break-It |
| P0R-05 | Important | Maqsad aur tareeqa alag likhe: "values sirf local" `Approved` (product design section 7), TTY aur `CI` ki shart `Candidate` (sawal 1). BR-08 `Approved` pehchan dikhane ke liye; source BR-12 `Candidate` (sawal 4). `cli/AGENTS.md` mein bhi `Candidate` | `02-roles`, `03-business-rules`, `03-security`, `02-data-model`, `cli/AGENTS.md` |
| P0R-06 | Important | P0-02: masking hamesha on, `--show-values` flag hi nahin (diya jaye to R1). P0-03: flag, R4, un ka JSON aur Test 3 ki R4 row ek saath, owner sawal 1 ke jawab ke baad. Har unit report mein laagu tests ki ginti; chhora test pass nahin. Brief ki tag table bhi | roadmap units aur Tests; `04` R4 row; `02` error codes; brief |
| P0R-07 | Minor | `not_run` ki jagah `checks`; `status` ki values "ya" se, table mein seedha `\|` nahin. Saari tables ki column ginti script se jaanchi | `02` Fields |

## Ikhtilaf (saboot ke saath)

Kisi finding ko ghalat nahin paya. Teen jagah hal Codex ki tajweez se thora mukhtalif hai:

1. **P0R-01, faisla kis ka:** Codex ne raasta chhupane ki tajweez di. Main mutafiq hoon aur yahi default likha. Lekin [product design](../prd/00-product-design.md) section 7 "Data Ki Hifazat" (owner `Approved`) logs mein "file ka naam, rule ID aur error" ki ijazat deta hai. Is liye yeh qaida `Candidate` hai aur owner sawal 7 bana; main ne approved design khud nahin badla.
2. **P0R-05, waqt:** Codex ne kaha owner ke faisle 1 aur 4 ke baad haisiyat ek jaisi likhein. Main ne abhi likh di, kisi sawal ko haan kahe baghair: jo product design mein pehle se `Approved` hai (values sirf local) usay `Approved`, aur exact shart `Candidate`. Is se Codex ko faisle ka intezar bhi saaf hai.
3. **P0R-02, stylesheet hatane ka test:** asal pack se stylesheet hatane par adhoora case nahin banta, pack hi `Invalid` ho jata hai, kyunke engine `status()` har stylesheet ka SHA-256 milata hai ([`cache.rs` 124–160](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/cache.rs#L124-L160)). Is liye yeh test adapter ke `#[cfg(test)]` seam se, engine ki report mein se stylesheet nikal kar; asal pack wala raasta R6 ke test mein pehle se hai.

## Engine 0.4.0 Se Tasdeeq

Sab published package ke source se (`static.crates.io` ki `.crate`, SHA-256 `36c8aa69…` pehle se mila hua):

- Finding ka matn `einvoice_svrl::normalize_space` se ([`report.rs` 574–582](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L574-L582)); location ghayab ho to khaali string ([`report.rs` 546–552](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L546-L552)).
- `StylesheetReport { name, version, sha256, … }` ([`report.rs` 156–162](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L156-L162)); schema error ke saath `Transform` report ki `failure` banta hai ([`validator.rs` 570–599](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/validator.rs#L570-L599)).
- Load par stylesheets ki list: `FetchedRuleSet::manifest()` aur public `RuleSet::parse` → `stylesheets()` (`name`, `version`, `sha256`). Peppol manifest mein `CEN-EN16931-UBL` (version 1.3.16) aur `PEPPOL-EN16931-UBL` (version na ho to bundle ka 3.0.22) ([`catalogue.rs` 1438–1462](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/catalogue.rs#L1438-L1462)). Poore hashes pins se.
- Fetch har source alag: from-dir ki file ka hash ghalat ho to `?` se wahin error; phir pichli download; phir network ([`fetch/mod.rs` 408–447](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L408-L447)). Purana pack do renames se badalta hai ([309–317](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L309-L317)).

Build, Cargo, engine, CI ya Peppol tests nahin chalaye; sirf docs aur source.

## Owner Ke Sawal

1–6 [pichli report](claude-p0-gap-fixes-2026-12-14.md#owner-ke-sawal-meri-tajweez-ke-saath) wale, abhi `Pending`. Sawal 2 mein had bytes mein: **20 MiB = 20,971,520 bytes** (20 MB decimal = 20,000,000 nahin). Naya:

7. **File ka naam (P0R-01):** masked mode mein report mein file ka naam dikhe ya nahin? Teen raaste:
   1. **Kabhi nahin, sirf `#n`** (docs ka default): sab se mehfooz, test aasaan; user `#n` ko apni command aur `ls` se milata hai.
   2. **Hamesha naam** (product design jaisa): aasaan, magar naam mein IBAN jaisi value ho to CI log mein jati hai.
   3. **Sirf local terminal par naam** (`--show-values` wali shart): darmiyana, lekin output terminal par mukhtalif aur tests zyada.

   Tajweez: P0 ke liye 1; demand test mein log pareshan hon to V1 mein 3.

Code shuru karne ki haan ("P0 Build Approved") P0-00d ke baad alag se. P0-03 sawal 1 ke jawab ke baghair shuru nahin hogi.
