Document Status: Draft (2026-12-22; owner ki manzoori baqi)

# Release Ki Tayyari: CLI

Sirf kaghaz par. Push, merge, tag, `production` aur GitHub Release mein se kuch nahin hua; har ek par owner ki alag haan chahiye. Jaanch ka paimana: Console `rules/production-checklist.md` (last reviewed 2026-10-02).

## Owner Se Chahiye

| # | Faisla | Tajweez |
| --- | --- | --- |
| 1 | `production` mein jaane wali files ki list ([neeche](#production-mein-kya-jayega)) | Manzoor karein |
| 2 | Pehli public release ka number | `0.3.0` ([kyun](#version)) |
| 3 | Tag kis commit par | `development` ke us commit par jo jaancha gaya ([kyun](#tag-kahan)) |
| 4 | `.github/workflows/` `production` mein | Nahin: `ci` aur `web` `development` par chalte hain, `release-build` tag par ([ADR-011](../decisions/ADR-011-do-branches.md)). Default branch `production` hai, is liye haath se ya tareekh se chalane ke liye file wahan chahiye hogi |
| 5 | GitHub issue ka form jo asal invoice lagane se roke | Haan, release se pehle (chhota kaam) |
| 6 | Mac aur Windows ki code signing (paid) | Abhi nahin; [muft raasta](#signing) README mein |

## Production Mein Kya Jayega

`production` abhi khaali hai (sirf pehla commit). 251 files, 2.9 MB. 2026-12-22 ko in hi files ka alag folder bana kar container mein build, 42 tests, clippy aur `cargo install` chalaye: sab pass, aur README ka koi link nahin toota. Neeche ke commands ek naqli clone mein chalaye: bilkul yahi 251 files bani.

| Kya | Files | Kyun |
| --- | --- | --- |
| `core/`, `cli/`, `rules-pack/` | 132 | Program, us ke tests aur wazahatein |
| `vendor/` | 67 | Engine ki patch wali copy; is ke baghair build nahin hota |
| `examples/` | 25 | 24 farzi invoices aur CI ki misaal; README inhein istemal karta hai |
| `scripts/` | 18 | Jaanch ke scripts, taa-ke koi bhi hamare dawe khud chala kar dekh sake |
| `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `deny.toml`, `versions.lock.json` | 6 | Build ki settings aur pakke versions |
| `README.md`, `LICENSE`, `.gitignore` | 3 | Public files |

**Nahin jayega:** `Docs/`, har `AGENTS.md`, `.github/`, `web/` aur `design.tokens.json` (pages ka apna faisla), khaali `server/` aur `docker/`, `.gitkeep`.

Files banane ka tareeqa, taa-ke list se bahar kuch na jaye:

```text
git switch production
git rm -rq --ignore-unmatch .
git checkout <tag> -- Cargo.toml Cargo.lock rust-toolchain.toml clippy.toml deny.toml \
  versions.lock.json LICENSE README.md .gitignore core cli rules-pack vendor scripts examples \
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

- **Faisla (tajweez):** tag `development` ke jaanche hue commit par; `production` ka commit usi ki saaf copy, bina naye tag ke.
- **Kyun:** jo cheez CI aur paanch platforms par jaanchi gayi, tag bilkul usi par ho.
- **Doosra option:** tag `production` ke commit par. Tab GitHub ka "Source code" zip bhi `Docs/` ke baghair hoga, magar tag us commit par hoga jis par CI nahin chali.
- **Badalna ho to:** agli release se badal sakta hai; purane tags nahin hilte.

## Qadam Ba Qadam

Har "Owner" wala qadam alag haan hai. Koi qadam fail ho to wahin rukna.

**A. Merge (`0.1.0`)**
1. Ho gaya: CLI (`0.1.0`) aur pages (`0.2.0`) `development` mein merge; owner ne jaanch se pehle merge chuna ([ADR-011](../decisions/ADR-011-do-branches.md)).
2. Codex ki [CLI jaanch](../briefs/codex-cli-v1-review-2026-12-22.md) aur [pages jaanch](../briefs/codex-w0-review-2026-12-22.md); Blocker aur Important theek.
3. **Owner:** push. Us se pehle `gitleaks git . --redact`.
4. CI ki chhe jobs GitHub par, pehli dafa.
5. README ka install command tag se, saaf container mein; phir `examples/github-actions.yml` ka hissa. CI isay checkout se chalati hai, tag se nahin.
6. `release-build` tag ke push par khud chalta hai (`0.2.2` se): paanch platforms, kuch upload nahin. Windows aur macOS Intel pehli dafa yahin chalenge.

**B. Aakhri jaanch `development` par** (`staging` branch nahin; tareeqe par owner ki haan `Pending`)

7. `development` ka ek commit chuno jis par CI aur `release-build` pass hon; aage sirf wahi.
8. Haath se, ek asal Windows aur ek Mac par: `rules update`, ek pass, ek fail, `--compare`, `--support-report`, net band kar ke check, `rules update` ke beech mein net band.
9. Gap Finder `release` aur [checklist](#production-checklist) dobara, taaza saboot ke saath.

**C. Release (`0.3.0`)**

10. README: "there is no public release yet" hatana; binaries, SHA-256 milane aur Mac/Windows ki hidayat jorna; tag `0.3.0` README aur misaal mein. Issue ka form.
11. `release-build.yml` mein ek qadam jo archives ko **draft** release par lagaye. Abhi file mein nahin, aur aazmaya nahin:

    ```yaml
    # inputs: tag (khaali = sirf jaanch, jaise abhi); sirf is job ko contents: write
    - name: Attach to the draft release
      if: inputs.tag != ''
      env: { GH_TOKEN: "${{ github.token }}", TAG: "${{ inputs.tag }}" }
      run: |
        test "$(gh release view "$TAG" --json isDraft --jq .isDraft)" = true
        gh release upload "$TAG" dist/*
    ```

12. **Owner:** `0.3.0` ka commit, tag, push. CI hari hone tak intezar.
13. `gh release create 0.3.0 --draft --verify-tag`, phir build tag ke saath. Draft sirf owner ko nazar aata hai.
14. Draft se paanchon archives utaar kar SHA-256 milana aur `scripts/v1_binary.py` se jaanchna.
15. **Owner:** `production` branch ka commit (upar ka tareeqa, files ki list manzoor-shuda list se milti ho) aur push.
16. **Owner khud:** GitHub par "Publish release". Yahi production deploy hai; agent yeh nahin karta.
17. Fauran baad: naye user ki tarah public link se utaar kar chalana; Console `projects/invoicespan.md` ka khulasa.

## Wapsi (Rollback)

Server ya database nahin, is liye wapsi ka matlab hai logon ko kharab version milna band karna.

| Kya bigra | Kya karna |
| --- | --- |
| Binary kharab, ya ghalat `PASS` nikla | **Owner:** release ko dobara draft kare (download fauran band). README par tanbeeh. Theek kar ke agla number, maslan `0.3.1` |
| Pichli release theek thi | Usi ko "Latest" banana, README ka tag pichla. (Pehli release par yeh raasta nahin) |
| `production` ka commit ghalat | `git revert`, phir push. Force push nahin |
| Tag ghalat | Tag mitana ya hilana nahin; agla number |
| OpenPeppol aitraaz kare | `peppol` ki fetch agle version mein band; `xrechnung` aur `en16931` KoSIT ki files par chalte rahenge |
| Kisi publisher ne file hatayi ya badli | Fetch hash par ruk jata hai (exit 5), ghalat rules nahin chalte. Naye pins ke saath agla number |

Jo binary kisi ke computer par pahunch gayi woh wapas nahin aati, aur `ispan` khud update nahin dekhta. Is liye ghalat `PASS` par README aur release note dono mein likhna lazmi.

**Mashq (abhi nahin hui):** qadam 13 ke draft par draft banana, hatana aur dobara banana, publish se pehle.

## Signing

Binaries par Apple ya Microsoft ke dastakhat nahin. Browser se utaari file par Mac aur Windows tanbeeh dikha sakte hain; asal shakal qadam 8 par dekhni hai.

- **Muft:** SHA-256 milana aur ek dafa ijazat dena, README mein tareeqa; ya source se install.
- **Paid (baad mein, demand par):** Apple Developer Program aur Windows ka certificate, dono saalana kharch; qeemat us waqt dekhni hogi.

## Production Checklist

Level: `Source checked`, 2026-12-22, CLI ki branch par (ab `development`). Release se pehle dobara.

| Item | Status | Saboot ya wajah |
| --- | --- | --- |
| V1 ke features poore, owner ne manzoor kiye | Not run | Code V1-01 se V1-13 bana; Codex ki jaanch aur owner ki manzoori baqi |
| Gap Finder `release` | Not run | Qadam 9 |
| Privacy policy, terms | Not applicable | Account nahin, koi data jama nahin hota; README ka Privacy hissa. Pages ki site ka alag |
| Support ka raasta | Fail | GitHub Issues khule hain, magar form nahin; koi asal invoice laga sakta hai. Qadam 10 mein theek hoga |
| Engineering Rules lock | Pass | Console 0.2.11, ADR-004 D-08 |
| Secrets | Pass | `gitleaks`, har commit se pehle; push se pehle poori history par |
| Dependency audit | Pass | `cargo deny check` (advisories, licenses, sources) |
| Ports, admin, HTTPS, login, rate limit | Not applicable | Server, database ya login nahin |
| CI ke paas zaroorat se zyada access nahin | Pass | `contents: read`, koi secret nahin. Qadam 11 sirf ek job ko `contents: write` dega |
| Database, backup, migration | Not applicable | Kuch save nahin hota; rules ka cache dobara ban jata hai |
| Production mein test data nahin | Pass | Sirf farzi misaalein, README mein likhi hui |
| Critical rules ke tests | Pass | Official cases aur KoSIT validator se muqabla, ghalat PASS 0, ghalat reject 0 ([report](../reports/claude-cli-v1-2026-12-22.md)) |
| Break-It, reviewer ke tareeqon samet | Not run | Hamare chale; Codex ke baqi |
| `development` ke chune hue commit par haath se | Not run | Qadam 8 |
| Autodeploy band | Pass | Koi workflow release ya upload nahin karta |
| Rollback likha aur aazmaya | Not run | Likha hai; mashq qadam 13 par |
| Release ka tag | Not run | Qadam 12 |
| Uptime, logs, health, runbooks | Not applicable | Server nahin. Is ki jagah: har hafte `fetch-smoke` chale, taa-ke kisi publisher ki file hatne ka pata user se pehle chale (tajweez) |
| Domain, DNS, SSL | Not applicable | Sirf pages ka |
| Docs asal haalat batate hain | Pass | Is branch par; root `AGENTS.md` ki chand lines merge par ([report](../reports/claude-cli-v1-2026-12-22.md)) |
| Console `projects/invoicespan.md` | Not run | Qadam 17 |
| Permission ke negative tests, audit log | Not applicable | Users ya roles nahin |
| Personal data ki list, kitni dair | Pass | Invoice sirf memory mein; disk par nahin (`p0_privacy.py`) |
| Error tracking | Not applicable | Jaan boojh kar nahin: program apne aap kuch nahin bhejta. User `--support-report` khud bhejta hai |

## Release Ke Baad Ki Tareekhein

- **2027-02-22:** `--profile peppol` khud 3.1.0 par jata hai.
- **2027 ke shuru (andaza):** KoSIT ki nayi XRechnung configuration. Naye pins, KoSIT se dobara muqabla, naya version.
