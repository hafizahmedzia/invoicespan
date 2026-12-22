Document Status: In Use (2026-12-22)

# Report: CLI V1 (Phase 1), V1-01 Se V1-10

- **Kis ne:** Claude, branch `claude/cli-v1` (`development` ke `53883a1` se). Push, tag aur version nahin; merge par.
- **Nateeja:** V1 ka code ban gaya. `ispan` ab Peppol 3.0.22 aur 3.1.0, aur XRechnung 3.0.2 ki Invoice aur Credit Note jaanchta hai, aur har fatal rule ki wazahat deta hai. Local checks sab pass; ghalat `PASS` aur ghalat reject 0.
- **Agla qadam:** Codex ki jaanch ([brief](../briefs/codex-cli-v1-review-2026-12-22.md)), phir owner ki haan se merge aur push.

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
| V1-10 | yeh commit | Privacy ke 22 naye cases, README, misaal, docs, yeh report, Codex ki brief |

## Checks (Linux container, OrbStack)

| Check | Nateeja |
| --- | --- |
| fmt, clippy, `cargo deny`, `check_versions.py`, `check_vendor.py` | Pass |
| `cargo test --workspace` | 36 pass; 4 conformance wale alag chale, pass |
| Peppol 3.0.22 official | 674 cases (581 Invoice, 93 Credit Note), 683 / 683 tawaqqo |
| Peppol 3.1.0 official | 711 cases (617 Invoice, 94 Credit Note), 762 / 762 tawaqqo |
| XRechnung banam KoSIT validator 1.6.3 | 1,395 files, farq 0. In mein 1,119 official mutants. 16 par schema ghalti ke baad hamari jaanch adhoori (`INCOMPLETE`), `PASS` nahin |
| CLI contracts | 119 |
| Privacy | 100 (78 purane, 22 naye: Credit Note, XRechnung, Extension, compare ke dono side) |
| `rules update` / `use` | 41 offline, 2 online |
| Fetch, rukawat, wajah, network, ginti | 10/10, 7/7, pass, pass, pass |
| Samples | 24 files, dono Peppol versions par, 48 / 48 |
| Wazahat ki coverage | 420 / 420, 548 / 548, 347 / 347; ulte namoone 10/10 |
| README ke commands | Jaise likhe hain waise chale, install ke ilawa (tag abhi nahin) |
| Gitleaks | 13 commits aur maujooda files, kuch nahin mila |

### Binaries

| Platform | Haalat |
| --- | --- |
| Linux arm64 | Package bana, naye user wala poora test pass |
| Linux x64 | Package bana, poora test pass (Mac ke andar x64 ki naqal par) |
| macOS Apple | Package bana, poora test pass. Yeh OrbStack se bahar, seedha Mac par chala |
| macOS Intel, Windows x64 | Code aur tests compile hue. **Chale nahin**: GitHub ke runners chahiye |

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
3. **`core/src/engine/einvoice.rs` 685 lines:** 700 ki had ke qareeb. Agla izafa ho to pehle fetch wala hissa alag file mein.
4. **Agli KoSIT configuration** (andaza 2027 ke shuru mein): nayi pins aur dobara muqabla.
5. **Fuzool file:** `2d43601` mein Python ki cache file (`scripts/__pycache__/`, 19 KB) ghalti se commit hui; V1-10 mein hatayi aur `.gitignore` mein likhi. History mein rahegi; us mein koi raaz nahin.
6. **Locked docs mein badla:** sirf misaal aur ginti (`02-data-model.md` golden 35 se 44; `05-ui-design-system.md` compare ki misaal ki shakal). Koi faisla nahin badla.

## Owner Ke Faisle

| Kya | Meri tajweez |
| --- | --- |
| Codex ki jaanch ke baad merge, push, tag `0.1.0` | Haan, usi tarteeb se |
| Windows par rang | Abhi band: purani Windows terminal rang ke codes ko kachra dikhati hai. Chahiye to `anstream` ko seedhi dependency banane ki ijazat; yeh crate clap ke saath binary mein pehle se hai. `05` ki rang wali line bhi tab badlegi |
| Upstream ko 3.1.0 ka patch dena (PR) | Haan, warna har naye engine par patch dobara lagana hoga |
| Public release | Nahin, jab tak OpenPeppol ka license jawab na aaye |

## Disk Ka Hisaab

| Kya | Kitna | Haalat |
| --- | --- | --- |
| Volumes `invoicespan-cache-cli-target`, `invoicespan-cache-cli-registry` | 7.9 GB | Hata diye |
| Containers `invoicespan-cli-dev`, `invoicespan-cli-offline` | — | Hata diye |
| `~/Documents/Claude/invoicespan-engine-test-2026-12-22/` (Mac ka build, official sources, nateeje) | 589 MB | Hata kar 3.6 MB; `texts/`, `scripts/`, `out/` baqi, wazahat dobara banane ke liye |
| `~/Documents/Claude/invoicespan-cli-v1/` (yeh worktree) | Sirf repo | Merge tak rahega |

Image `rust:1.100.1-bookworm` aur `invoicespan-web-*` volumes mere nahin; chhue nahin.
