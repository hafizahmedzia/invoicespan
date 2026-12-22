Document Status: Approved (owner, 2026-12-22). Publish se theek pehle owner ki aakhri haan.

# Release Ki Tayyari: CLI

Pehli release `0.3.0` ka plan aur record. Jaanch ka paimana: Console `rules/production-checklist.md` (last reviewed 2026-10-02).

## Owner Se Chahiye

Sab `Approved` (owner, 2026-12-22: "sab manzoor"). Publish ka button agent dabata hai, magar sirf owner ki aakhri haan ke baad.

| # | Faisla | Tajweez |
| --- | --- | --- |
| 1 | `production` mein jaane wali files ki list ([neeche](#production-mein-kya-jayega)) | Manzoor karein |
| 2 | Pehli public release ka number | `0.3.0` ([kyun](#version)) |
| 3 | Tag kis commit par | `development` ke us commit par jo jaancha gaya ([kyun](#tag-kahan)) |
| 4 | `.github/workflows/` `production` mein | Nahin: `ci` aur `web` `development` par chalte hain, `release-build` tag par ([ADR-011](../decisions/ADR-011-do-branches.md)). Haath se ya tareekh se chalane ke liye file default branch (`production`) par chahiye hogi |
| 5 | `.github/ISSUE_TEMPLATE/` (2 files) `production` mein: form jo asal invoice lagane se rokta hai. GitHub yeh sirf default branch se uthata hai | Haan. Form ban gaya; `.github/` ka baqi hissa phir bhi nahin jayega |
| 6 | Mac aur Windows ki code signing (paid) | Abhi nahin; [muft raasta](#signing) README mein |
| 7 | Tayyar archives draft release tak kaise pahunchein ([qadam 11](#qadam-ba-qadam)) | Tag ke build se ek din ke Actions artifacts, phir wohi files draft mein |
| 8 | GitHub par private security report chalu karna (muft) | Haan. Chalu ho gaya (2026-12-22): `SECURITY.md` aur issue form isi ka link dete hain |
| 9 | "Immutable releases" (shaya release phir badal nahin sakti) | Pehli release tak band, taa-ke [wapsi](#wapsi-rollback) ho sake; baad mein chalu |
| 10 | `Docs/` ka public hissa kahan rahe | `development` par hi; `briefs/`, `reports/`, `repo-map/` baad mein private. Baqi docs ab un ka link nahin dete |

## Production Mein Kya Jayega

`production` abhi khaali hai (sirf pehla commit). 262 files (`0.3.0` par gini). 2026-12-22 ko `0.1.0` ki files ka alag folder bana kar container mein build, 42 tests, clippy aur `cargo install` chalaye: sab pass, aur README ka koi link nahin toota.

| Kya | Files | Kyun |
| --- | --- | --- |
| `core/`, `cli/`, `rules-pack/` | 135 | Program, us ke tests aur wazahatein |
| `vendor/` | 67 | Engine ki patch wali copy; is ke baghair build nahin hota |
| `examples/` | 25 | 24 farzi invoices aur CI ki misaal; README inhein istemal karta hai |
| `scripts/` | 21 | Jaanch ke scripts, taa-ke koi bhi hamare dawe khud chala kar dekh sake |
| `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `deny.toml`, `versions.lock.json` | 6 | Build ki settings aur pakke versions |
| `README.md`, `LICENSE`, `.gitignore`, `SECURITY.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | 6 | Public files |
| `.github/ISSUE_TEMPLATE/` | 2 | Issue ka form (faisla 5) |

**Nahin jayega:** `Docs/`, har `AGENTS.md`, `.github/workflows/`, `web/` aur `design.tokens.json` (pages ka apna faisla), khaali `server/` aur `docker/`, `.gitkeep`.

Files banane ka tareeqa, taa-ke list se bahar kuch na jaye:

```text
git switch production
git rm -rq --ignore-unmatch .
git checkout <tag> -- Cargo.toml Cargo.lock rust-toolchain.toml clippy.toml deny.toml \
  versions.lock.json LICENSE README.md SECURITY.md CONTRIBUTING.md CHANGELOG.md .gitignore .github/ISSUE_TEMPLATE core cli rules-pack vendor scripts examples \
  ':(exclude,glob)**/AGENTS.md' ':(exclude,glob)**/.gitkeep'
git ls-files | grep -E 'AGENTS|Docs|\.gitkeep'      # kuch nahin aana chahiye
```

`development` ko `production` mein **merge nahin** karna: merge `Docs/` ko history samet le aayega.

## License Notices

| Cheez | License | Archive mein kahan |
| --- | --- | --- |
| InvoiceSpan ka code aur wazahatein | Apache-2.0 | `LICENSE` |
| Engine `einvoice-validator`, `einvoice-xpath-eval` (badle hue) | MIT | `LICENSES.txt`; oopar likha hai ke badle gaye aur patch kahan hai |
| UBL 2.1 ke schemas (binary ke andar) | OASIS ka notice | `LICENSES.txt` |
| CII D16B ke schemas (binary ke andar) | UN/CEFACT ka notice | `LICENSES.txt` |
| W3C ke schema hisse | W3C-19980720 | `LICENSES.txt` |
| Baqi Rust crates | Har ek ka apna; ijazat wali list `deny.toml` | `LICENSES.txt`, har crate ka naam aur poora matan |
| Rust ki standard library (Linux par musl bhi) | MIT / Apache-2.0 aur doosre | `COPYRIGHT-RUST.html` |

- `scripts/v1_package.py` yeh khud banata hai; kisi crate ka license matan na mile, ya OASIS, UN/CEFACT, W3C mein se koi notice ghayab ho, to build ruk jata hai.
- **Binary mein nahin:** OpenPeppol, CEN (EUPL-1.2) aur KoSIT ke rules. `scripts/v1_binary.py` har binary mein official rule messages dhoondta hai aur mile to fail.
- **OpenPeppol:** ijazat maangi thi, jawab nahin aaya. README yahi likhta hai. Release ka faisla owner ka ([ADR-010](../decisions/ADR-010-cli-v1-poora.md) B). Yeh qanooni mashwara nahin.

## Version

| Kab | Version | Wajah |
| --- | --- | --- |
| CLI V1 `development` mein merge | `0.1.0` | Phase 1 shuru (Console ka phase wala qaida). README aur CI ki misaal mein yahi tag likha hai |
| Wazahat pages merge | `0.2.0` | Phase 2 |
| Pehli public release | `0.3.0` | Phase 3 (Release). `0.` sach batata hai ke cheez nayi hai |
| Poori tarah stable | `1.0.0` | Sirf owner ke kehne par |

Version barhane par teen files badalti hain: `Cargo.toml`, `versions.lock.json`, aur `cargo update --workspace --offline` se `Cargo.lock`. `0.1.0` ke saath aazmaya: `check_versions.py` aur tests pass.

### Tag Kahan

- **Faisla (owner, 2026-12-22):** tag `development` ke jaanche hue commit par; `production` ka commit usi ki saaf copy, bina naye tag ke.
- **Kyun:** jo cheez CI aur paanch platforms par jaanchi gayi, tag bilkul usi par ho.
- **Doosra option:** tag `production` ke commit par. Tab GitHub ka "Source code" zip bhi `Docs/` ke baghair hoga, magar tag us commit par hoga jis par CI nahin chali.
- **Badalna ho to:** agli release se badal sakta hai; purane tags nahin hilte.

## Qadam Ba Qadam

Har "Owner" wala qadam alag haan hai. Koi qadam fail ho to wahin rukna.

**A. Merge (`0.1.0`)**
1. Ho gaya: CLI (`0.1.0`) aur pages (`0.2.0`) `development` mein merge; owner ne jaanch se pehle merge chuna ([ADR-011](../decisions/ADR-011-do-branches.md)).
2. Ho gaya: doosri nazar ki poori jaanch, aur us ki kamiyan `0.2.4` mein theek (yeh release wale faisle baqi).
3. Ho gaya: push, har dafa `gitleaks git . --redact` ke baad.
4. Ho gaya: CI ki chhe jobs aur `web` GitHub par pass (`0.2.4` se `0.2.7`).
5. README ka install command tag se, saaf container mein; phir `examples/github-actions.yml` ka hissa. CI isay checkout se chalati hai, tag se nahin.
6. Ho gaya: `release-build` paanch platforms par pass (`0.2.7`), Windows aur macOS Intel samet.

**B. Aakhri jaanch `development` par** (`staging` branch nahin; tareeqe par owner ki haan `Pending`)

7. `0.3.0` ka tag hi woh commit hai jis par CI aur `release-build` pass hon; aage sirf wahi.
8. Haath se. **Mac: ho gaya** (2026-12-22, Apple Silicon, macOS 27.3, `0.2.7` ka code): `rules update`, pass, fail, `--compare`, `--support-report`, net band kar ke check, net ke baghair download, aur beech mein rok kar dobara download. **Windows: nahin hua**, owner ke paas Windows computer nahin; sirf GitHub ki Windows machine par script se. Release note mein yahi likha jata hai.
9. [Checklist](#production-checklist) dobara: ho gaya (`0.3.0`). Gap Finder ka `release` mode doosre model se: nahin hua; us ki jagah Codex ki do poori jaanchein (31 aur 11 nukte) aur un ka hal.

**C. Release (`0.3.0`)**

10. Ho gaya (`0.3.0`): README mein download, SHA-256 aur Mac/Windows ki hidayat; tag README aur misaal mein.
11. Archives draft tak: raasta **A** (faisla 7), `0.3.0` se `release-build.yml` mein. Doosre options record ke liye:

    | Raasta | Kaise | Kami |
    | --- | --- | --- |
    | **A (tajweez)** | Release tag ka build paanch archives aur `.sha256` ek din ke Actions artifact mein rakhe; owner wohi files utaar kar draft release mein lagaye | Us ek din mein koi bhi GitHub user unhein utaar sakta hai |
    | B | Ek alag job khud draft par lagaye | Us job ko repo par likhne ki ijazat (`contents: write`) deni hogi |
    | C | Archives owner ke Mac par banen | Windows aur macOS Intel wahan nahin bante |

    Ek hi binary se archive har dafa byte-byte wahi banta hai (`v1_package.py` khud do dafa bana kar milata hai). Binary khud har build par wahi banegi, iska daawa nahin: is liye jaanche hue archives hi rakhne hain, dobara banane nahin.

12. `0.3.0` ka commit, tag, push. CI hari hone tak intezar.
13. `gh release create 0.3.0 --draft --verify-tag`, phir usi tag ke build ke archives us mein. Draft un sab ko nazar aata hai jinhein repo mein push ki ijazat hai; aam logon ko nahin.
14. Draft se paanchon archives utaar kar SHA-256 milana aur `scripts/v1_binary.py` se jaanchna.
15. **Owner ki aakhri haan**, phir `production` branch ka commit (upar ka tareeqa, alag copy mein, files ki list manzoor-shuda list se milti ho) aur push.
16. Usi haan par agent "Publish release" dabata hai aur website [deploy](phase-02-roadmap.md#deploy-w0-02) karta hai (owner, 2026-12-22, sirf is release ke liye; agli release par dobara poochna).
17. Fauran baad: naye user ki tarah public link se utaar kar chalana; Console `projects/invoicespan.md` ka khulasa.

## Wapsi (Rollback)

Server ya database nahin, is liye wapsi ka matlab hai logon ko kharab version milna band karna.

| Kya bigra | Kya karna |
| --- | --- |
| Binary kharab, ya ghalat `PASS` nikla | **Owner:** release ke note aur README par tanbeeh (kaunsa version, kaunse SHA-256), phir release ko dobara draft kare (download band). Theek kar ke agla number, maslan `0.3.1` |
| "Immutable releases" chalu ho | Shaya release ki files badli ya hatayi nahin ja saktin: sirf tanbeeh aur agla number |
| Pichli release theek thi | Usi ko "Latest" banana, README ka tag pichla. (Pehli release par yeh raasta nahin) |
| `production` ka commit ghalat | `git revert`, phir push. Force push nahin |
| Tag ghalat | Tag mitana ya hilana nahin; agla number |
| OpenPeppol aitraaz kare | `peppol` ki fetch agle version mein band; `xrechnung` aur `en16931` KoSIT ki files par chalte rahenge |
| Kisi publisher ne file hatayi ya badli | Fetch hash par ruk jata hai (exit 5), ghalat rules nahin chalte. Naye pins ke saath agla number |

Jo binary kisi ke computer par pahunch gayi woh wapas nahin aati, aur `ispan` khud update nahin dekhta. Is liye ghalat `PASS` par README aur release note dono mein likhna lazmi.

**Mashq (abhi nahin hui):** qadam 13 ke draft par draft banana, hatana aur dobara banana, publish se pehle. Is se shaya release ko wapas draft karna sabit nahin hota; woh ek alag khaali test repo mein aazmana hoga (owner ki haan se). Source tag se install phir bhi mumkin rehta hai.

## Signing

Binaries par Apple ya Microsoft ke dastakhat nahin. Browser se utaari file par Mac aur Windows tanbeeh dikha sakte hain; Mac par dekha (2026-12-22): browser wali nishani ke saath program nahin chala, nishani hatane par chala. Windows par nahin dekha.

- **Muft:** SHA-256 milana aur ek dafa ijazat dena, README mein tareeqa; ya source se install.
- **Paid (baad mein, demand par):** Apple Developer Program aur Windows ka certificate, dono saalana kharch; qeemat us waqt dekhni hogi.

## Production Checklist

Level: `Source checked`, 2026-12-22, CLI ki branch par (ab `development`). Release se pehle dobara.

| Item | Status | Saboot ya wajah |
| --- | --- | --- |
| V1 ke features poore, owner ne manzoor kiye | Pass | V1-01 se V1-13; doosri nazar ki do jaanchein, un ke nukte `0.2.4` aur `0.2.7` mein; owner ne release manzoor ki (2026-12-22) |
| Gap Finder `release` | Not run | Qadam 9 |
| Privacy policy, terms | Pass | Account nahin, koi data jama nahin; README ka Privacy hissa aur site ka `/privacy/` |
| Support ka raasta | Pass | Issue form, `SECURITY.md`; private report chalu. Form `production` ke push ke baad nazar aayega |
| Engineering Rules lock | Pass | Console 0.2.11, ADR-004 D-08 |
| Secrets | Pass | `gitleaks`, har commit se pehle; push se pehle poori history par |
| Dependency audit | Pass | `cargo deny check` (advisories, licenses, sources) |
| Ports, admin, HTTPS, login, rate limit | Not applicable | Server, database ya login nahin |
| CI ke paas zaroorat se zyada access nahin | Pass | `contents: read`, koi secret nahin. Raasta A yahi rakhta hai; sirf raasta B ek job ko `contents: write` dega |
| Database, backup, migration | Not applicable | Kuch save nahin hota; rules ka cache dobara ban jata hai |
| Production mein test data nahin | Pass | Sirf farzi misaalein, README mein likhi hui |
| Critical rules ke tests | Pass | Official cases aur KoSIT validator se muqabla, ghalat PASS 0, ghalat reject 0 ([report](../architecture/validation-evidence.md)) |
| Break-It, reviewer ke tareeqon samet | Pass | Dono ke chale (2026-12-22); `0.2.7` ke baad program ka code nahin badla |
| Haath se | Pass (sirf Mac) | Qadam 8; Windows par haath se nahin hua, owner ne aise hi manzoor kiya |
| Autodeploy band | Pass | Koi workflow release nahin banata aur na bana sakta (`contents: read`); website haath se |
| Rollback likha aur aazmaya | Not run | Likha hai; mashq qadam 13 par |
| Release ka tag | Not run | Qadam 12 |
| Uptime, logs, health, runbooks | Not applicable | Server nahin. Is ki jagah: har hafte `fetch-smoke` chale, taa-ke kisi publisher ki file hatne ka pata user se pehle chale (tajweez) |
| Domain, DNS, SSL | Not run | `invoicespan.ahmedzia.cc` deploy ke waqt; domain ki expiry 2027-04-11 |
| Docs asal haalat batate hain | Pass | Is branch par; root `AGENTS.md` ki chand lines merge par ([report](../architecture/validation-evidence.md)) |
| Console `projects/invoicespan.md` | Not run | Qadam 17 |
| Permission ke negative tests, audit log | Not applicable | Users ya roles nahin |
| Personal data ki list, kitni dair | Pass | Invoice sirf memory mein; disk par nahin (`p0_privacy.py`) |
| Error tracking | Not applicable | Jaan boojh kar nahin: program apne aap kuch nahin bhejta. User `--support-report` khud bhejta hai |

## Release Ke Baad Ki Tareekhein

- **2027-02-22:** `--profile peppol` khud 3.1.0 par jata hai.
- **2027 ke shuru (andaza):** KoSIT ki nayi XRechnung configuration. Naye pins, KoSIT se dobara muqabla, naya version.
