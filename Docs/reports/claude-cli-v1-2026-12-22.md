Document Status: In Use (2026-12-22)

# Report: CLI V1 (Phase 1), V1-01 Se V1-13

- **Kis ne:** Claude, branch `claude/cli-v1` (`development` ke `53883a1` se). Push, tag aur version nahin; merge par.
- **Nateeja:** V1 ka poora daaira ban gaya ([ADR-010](../decisions/ADR-010-cli-v1-poora.md)). `ispan` Peppol 3.0.22 aur 3.1.0, XRechnung 3.0.2 aur akela EN16931 jaanchta hai: UBL Invoice aur Credit Note, aur XRechnung aur EN16931 par CII bhi. Har fatal rule ki wazahat, aur support report. Local checks sab pass; ghalat `PASS` aur ghalat reject 0.
- **Agla qadam:** Codex ki jaanch ([brief](../briefs/codex-cli-v1-review-2026-12-22.md)), phir owner ki haan se merge aur push. Release ka poora raasta: [release ki tayyari](../roadmap/phase-03-release-tayyari.md).

## Kya Bana

| Unit | Commit | Kya |
| --- | --- | --- |
| Docs, dono lock | `e05ec4d` | Engine test, ADR-008, roadmap |
| V1-01 | `c879633` | Engine ki patch wali copy `vendor/`, `check_vendor.py` |
| V1-02 | `0a85063` | Kai profiles, scenarios, `INFO`, JSON schema 1 |
| V1-03 | `6658dc3` | Credit Note |
| V1-04 | `a52c40a` | XRechnung 3.0.2, ghalat profile par `FAIL` |
| V1-05 | `2d43601` | Peppol 3.1.0, default version tareekh se |
| V1-06 | `a64c681` | `--compare`, `--fail-on-next` |
| V1-07 | `b32303a` | `rules update`, `rules use` |
| V1-08a, b, c | `466efe7`, `ea576a1`, `825bdee` | Wazahatein 420, 548, 347 |
| V1-09 | `956f24b` | `release-build.yml`, package aur us ka test |
| V1-10 | `b68adc1` | Privacy ke 22 naye cases, README, misaal, docs, yeh report, Codex ki brief |
| V1-11 | `fae3270` | `--support-report`, ADR-010 |
| V1-12 | `b5d62b3` | `--profile en16931`, `profiles.toml` schema 3 |
| V1-13 | `9a590f4` | CII: engine test, rules ka chunao, masking, 736 wazahatein |

## Checks (Linux container, OrbStack)

| Check | Nateeja |
| --- | --- |
| fmt, clippy, `cargo deny`, `check_versions.py`, `check_vendor.py` | Pass |
| `cargo test --workspace` | 42 pass; 4 conformance wale alag chale, pass |
| Peppol 3.0.22 official | 674 cases (581 Invoice, 93 Credit Note), 683 / 683 tawaqqo |
| Peppol 3.1.0 official | 711 cases (617 Invoice, 94 Credit Note), 762 / 762 tawaqqo |
| KoSIT validator 1.6.3 se muqabla, UBL | XRechnung aur EN16931: 45 testsuite, 226 Schematron tests, 1,119 official mutants; farq 0 |
| Wahi, CII | 41 testsuite, 128 Schematron tests, 635 mutants, CEN ki 15 misaalein; farq 0. 9 par schema ghalti ke baad hamari jaanch adhoori (`INCOMPLETE`), `PASS` nahin |
| CEN ke apne unit tests | 1,140 files (1,131 UBL, 9 CII), 1,142 / 1,142 tawaqqo |
| CII ka engine test | 17,443 files, ghalat PASS 0, ghalat reject 0 ([report](claude-engine-test-cii-2026-12-22.md)) |
| CLI contracts | 140 |
| Privacy | 123: har profile, CII, compare ke dono side, support report |
| Support report | 24 cases: har field gina hua, invoice ki koi value nahin |
| `rules update` / `use` | 41 offline, 2 online |
| Fetch, rukawat, wajah, network, ginti | 10/10, 7/7, pass, pass, pass |
| Samples | 24 files, dono Peppol versions par, 48 / 48 |
| Wazahat ki coverage | UBL: Peppol 3.0.22 420, 3.1.0 548, XRechnung 348, EN16931 281. CII: XRechnung 401, EN16931 335. Sab poore; ulte namoone 10/10 dono format par |
| CI ke chhe jobs, ek naye container mein | Har job ke asal qadam pass; sirf `cargo-deny` aur `gitleaks` ka x64 install nahin chala |
| README ke commands | Jaise likhe hain waise chale, install ke ilawa (tag abhi nahin) |
| Gitleaks | Har commit se pehle, kuch nahin mila |

### Binaries

| Platform | Haalat |
| --- | --- |
| Linux arm64 | Package bana, naye user wala poora test pass |
| Linux x64 | Package bana, poora test pass (Mac ke andar x64 ki naqal par) |
| macOS Apple | Package bana, poora test pass. Yeh OrbStack se bahar, seedha Mac par chala |
| macOS Intel, Windows x64 | Code aur tests compile hue. **Chale nahin**: GitHub ke runners chahiye |

V1-13 ke baad chaaron dobara: Linux arm64 aur x64, macOS Apple pass (7 namoona reports, do CII ki); macOS Intel aur Windows compile.

Package mein `ispan`, `LICENSE`, 116 crates ke license matan aur Rust library ka copyright hai. 2,105 rule messages mein se koi binary mein nahin. Kuch shaya ya upload nahin hua.

## Kya Nahin Chala

- GitHub CI ka koi job (push nahin). `release-build` sirf tab chalega jab file `development` mein ho.
- Windows ki asal terminal, code signing, asal customer invoices (mana hai).
- Wazahatein kisi doosre ne abhi nahin parhin. Main ne har matan asal shart ke saamne parha, magar yeh aazaad jaanch nahin. 3.1.0 ke 166 naye ya badle hue rules aakhir mein dobara parhe; koi ghalti nahin mili.

## Wazahatein

- Matan apni zaban mein. Script har profile par dekhti hai: har fatal rule ki wazahat, sirf woh BT jo official binding ya rule khud batata hai, elements ke raaste asal hain, Invoice aur Credit Note ke naam sahi, official matn ki naqal nahin, ek jaise rule ka ek jaisa matan.
- **Jo pakka nahin:** `GR-R-001-1`, `-4`, `-6`, `-7`. Greek invoice number ke hisson ke naam (branch, series, serial number) rule mein nahin likhe; [Vertex ki public guide](https://developer.vertexinc.com/einvoicing/docs/greece-invoice-number-patterns) se liye. Yunani hukumat ki PDF nahin khuli (403). Kisi Greek jaankar se tasdeeq `Pending`.
- Warnings, `INFO` aur schema ki ghaltiyon ki wazahat nahin (V1 ka scope sirf fatal rules). XRechnung ki warnings German mein hain.

## Jaanne Wali Baatein

1. **Peppol 3.1.0 aur Yunan:** 3.1.0 ka `BR-CO-09` Greek VAT prefix `EL` radd karta hai, jabke isi release ka `GR-R-003` `EL` maangta hai. 2027-02-22 se `EL` wala har invoice `FAIL` hoga. Peppol ke release notes yeh maante hain; hamari ghalti nahin.
2. **Masking rule ID ko bhi chhu leti hai:** message ke andar `[BR-DE-TMP-32]` kabhi `[BR-***-TMP-32]` ban jata hai (jab country DE ho). `rule_id` field sahi rehta hai.
3. **Code files:** sab se lambi `scripts/p0_contracts.py`, 492 lines. Engine ka fetch wala hissa ab alag file mein hai (`core/src/engine/einvoice/cache.rs`).
4. **Agli KoSIT configuration** (andaza 2027 ke shuru mein): nayi pins aur dobara muqabla.
5. **Fuzool file:** `2d43601` mein Python ki cache file (`scripts/__pycache__/`, 19 KB) ghalti se commit hui; V1-10 mein hatayi aur `.gitignore` mein likhi. History mein rahegi; us mein koi raaz nahin.
6. **Locked docs mein badla:** V1-10 tak sirf misaal aur ginti. V1-11 se V1-13 ka daaira ADR-010 ke mutabiq PRD (01, 03, 04) aur architecture (01 se 05) mein likha.
7. **Text report ki jagah chhoti hui (V1-13):** `/Invoice/cac:TaxTotal[1]`, jaisa locked design ka namoona dikhata hai. Pehle engine ka lamba XPath aata tha; JSON mein ab bhi wahi hai.
8. **Meri do purani ghaltiyan, theek ho chuki:** (a) V1-08c mein `UBL-CR-646` ki wazahat reh gayi thi; ab coverage ki jaanch aise rules khud dhoondti hai. (b) V1-12 mein CEN ke 1,131 UBL unit tests mein se sirf 923 chale the, kyunke Invoice aur Credit Note folder ki ek jaise naam wali files ek doosre par likhi gayin. Ab sab chalte hain, farq 0, aur naam takrayen to script ruk jati hai.
9. **CI ki do jobs GitHub par fail hotin** (`privacy`: adhoore rules; `coverage`: tag `0.1.0` jo abhi hai nahin). Naye container mein asal qadam chala kar pakri aur theek ki.
10. **Wazahat pages ki branch:** us ka `RuleId` pattern chhote harf nahin maanta, is liye hamari `xrechnung-3.0.2.toml` par us ka build fail hoga. Merge se pehle wahan theek karna hai. Git ka merge khud bina takrao ke banta hai.

## Owner Ke Faisle

| Kya | Meri tajweez |
| --- | --- |
| Codex ki jaanch ke baad merge, push, tag `0.1.0` | Haan, usi tarteeb se |
| Windows par rang | Abhi band: purani Windows terminal rang ke codes ko kachra dikhati hai. Chahiye to `anstream` ko seedhi dependency banane ki ijazat; yeh crate clap ke saath binary mein pehle se hai. `05` ki rang wali line bhi tab badlegi |
| Upstream ko 3.1.0 ka patch dena (PR) | Haan, warna har naye engine par patch dobara lagana hoga |
| Public release | Faisla ho chuka ([ADR-010](../decisions/ADR-010-cli-v1-poora.md) B): OpenPeppol ke jawab ka intezar nahin. Baqi chhe sawal [release ki tayyari](../roadmap/phase-03-release-tayyari.md#owner-se-chahiye) mein |
| Root `AGENTS.md` | Do lines purani: Layers ki table aur Stack mein akela EN16931 aur CII nahin likhe. Rules ki file hai, is liye khud nahin badli; merge ke waqt owner ki haan se |

## Disk Ka Hisaab

| Kya | Kitna | Haalat |
| --- | --- | --- |
| Volumes `invoicespan-cache-cli-target`, `invoicespan-cache-cli-registry` | 4.3 GB | Hata diye |
| Containers `invoicespan-cli-dev`, `invoicespan-cli-offline`, `invoicespan-cli-ci` | — | Hata diye |
| `~/Documents/Claude/invoicespan-engine-test-2026-12-22/` (official sources, CII ke test files, Mac ka build) | 2.1 GB | Hata kar 4.9 MB; `texts/`, `scripts/`, `out/` baqi, wazahat aur test dobara banane ke liye |
| `~/Documents/Claude/invoicespan-cli-v1/` (yeh worktree) | Sirf repo | Merge tak rahega |

- **Mac par seedha chala:** macOS ki binary ka build aur test (container Mac ka program nahin chala sakta).
- **Meri ghalti:** ek dafa Quality Gates ka script galti se container ke bajaye seedha Mac par chal gaya. Us ne is worktree ke `target/` mein 949 MB banaya; fauran hataya. `~/.cargo` mein sirf Cargo ki apni index file chhui gayi, koi nayi file nahin bachi. Script ab container ke bahar chalne se inkaar karta hai.
- Image `rust:1.100.1-bookworm` aur `invoicespan-web-*` volumes mere nahin; chhue nahin.
