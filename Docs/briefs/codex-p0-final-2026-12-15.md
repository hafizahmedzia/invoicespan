Document Status: In Use (2026-12-15)

# Brief: InvoiceSpan Phase 0 Ka Baqi Kaam, Ek Saath (P0-03a, P0-04, P0-05, P0-06)

- **Kis Ke Liye:** Codex
- **Date:** 2026-12-15
- **Likha:** Claude
- **Branch:** `development`. Claude ka P0-04a aur yeh brief `claude/project-thread-opm4uw` se aate hain; owner ki merge commands (fast-forward aur agla khaali tag) ke baad yeh `development` par hain.
- **Manzoori:** owner, 2026-12-15: "har phase ke saare work units ek hi brief mein, goal mode mein, ek ke baad ek; har unit ki achhi tarah tasdeeq aur koi masla baqi na rahe." Is liye P0 ka baqi sara kaam isi ek brief mein hai. Pichhli brief [codex-p0-build-2026-12-14](codex-p0-build-2026-12-14.md) ke "Pakke Faisle" aur quality gates poori tarah laagu hain.
- **Purani brief ki jagah:** P0-04 aur P0-05 ke liye ab yahi brief chalti hai; [roadmap](../roadmap/phase-00-roadmap.md) mein P0-03a aur P0-06 nayi units hain.

## Goal Mode Ka Tareeqa

Units is tarteeb se, ek ke baad ek, bina owner se poochhe: **P0-03a → P0-04 → P0-05 → P0-06**. Har unit ke baad:

1. Quality gates: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`, `gitleaks git . --redact`. Jo local chal sakte hain woh CI ke scripts bhi (`scripts/p0_contracts.py`, `scripts/p0_privacy.py`, conformance runner).
2. Commit `<type>: <wazahat> (vX.Y.Z)` (types `docs`, `feat`, `fix`, `chore`), workspace version aur `versions.lock.json` usi number par, annotated tag `X.Y.Z` (agla khaali number, bina `v`), `git push --follow-tags origin development`.
3. Usi commit par GitHub ke saare CI jobs ka nateeja `gh` se dekho. Sab hare hon to agla unit. Koi job laal ho to wajah dhoondho aur theek karo (naya commit aur naya tag); "dobara chala kar pass" ko hal na gino, aur wajah report mein likho.
4. Report: `Docs/reports/codex-p0-build-2026-12-15.md` mein har unit ka hissa (agar din badle to `codex-p0-build-<naya date>.md`): kya bana, har laagu test ki ginti (kul, chale, pass, chhore wajah ke saath), Break-It, CI run ka link, risks, kya `Pending`. Phir `status.md` aur `handoff.md` ki "Aakhri update".

**Sirf in par ruko** aur report likh kar owner ko batao: nayi dependency ki zaroorat (D-03); koi CI job do koshishon ke baad bhi asal wajah se laal aur hal owner ke faisle ka mohtaj; Claude ki files ya docs mein aisi ghalti jo contract todti ho (matn khud mat badlo, neeche P0-04); production, staging, release, crates.io, koi public post ya bahari rabta. Baqi har cheez khud tay karo, docs ke mutabiq, aur report mein wajah likho.

**Hamesha:** OpenPeppol ya CEN ki koi file repo mein nahin (CI download karta hai, checkout se bahar). Fixtures aur samples sirf farzi data. OpenPeppol ka license jawab abhi nahin aaya, is liye koi bahari pilot ya team ko tool bhejna nahin. Docs ka matn (PRD, architecture) ghalat lage to khud mat badlo; finding likho, Claude theek karega. Sirf woh doc badlo jo layer AGENTS.md usi commit mein kehta hai.

## P0-03a: CI Mein `rules fetch` Ki Nakami (Commit `fix`)

**Kya hua:** `0.0.19` (`b309aad`) ke CI run [49516577086](https://github.com/hafizahmedzia/invoicespan/actions/runs/49516577086) ke pehle attempt mein `conformance` job ka `target/debug/ispan rules fetch peppol` `FETCH_FAILED` (exit 5) de kar ruka; dobara chalane par pass hua. Claude ne log dekha: step 10:16:21 par shuru, error 10:16:55 par, yani taqreeban 34 second. `einvoice-validator` 0.4.0 ka fetcher har file ki 5 koshishein karta hai, 2 second se shuru ho kar dugna intezar (2 + 4 + 8 + 16 = 30 s) aur 60 s ka timeout (`src/rulesets/fetch/mod.rs`). Yani andaza hai ke paanchon koshishein jaldi nakam hui (jaise HTTP 429/5xx ya connection reset), timeout nahin. Yeh **andaza** hai; asal wajah log mein nahin kyunke `core/src/engine/einvoice.rs` ka `fetch_rules` engine ki ghalti `map_err(|_| failed())` se phenk deta hai.

**Kaam:**

1. Wajah dhoondho: engine ki `Error` variants (0.4.0 source) dekho aur `fetch_rules` mein ghalti ko mehfooz qismon mein badlo, maslan `network` (connect, timeout, TLS, HTTP status ke number ke saath), `hash` (digest na mile), `source` (`--from-dir` ki file ghayab ya ghalat), `cache` (cache folder par likhna/rename). stderr par teesri line, maslan `cause: network (HTTP 503 from github.com)`. Is line mein koi file ka raasta, cache ka raasta ya engine ka poora matn nahin; sirf qism, HTTP status aur host. JSON nahin badalta (fetch ka sirf exit code aur stderr, [02](../architecture/02-data-model.md)). [04-api-contracts](../architecture/04-api-contracts.md) ka `rules fetch` hissa usi commit mein update karo (`cli/AGENTS.md` ke mutabiq).
2. CI mein har jagah jahan rules fetch hote hain (`fetch-smoke`, `conformance`, `privacy`, aur P0-04 ka `coverage`): ek chhota wrapper jo **sirf `network` qism** par zyada se zyada 3 dafa, 30 aur 60 second ruk kar, dobara chalaye, aur har koshish ki `cause` line log mein chhore. `hash`, `source`, `cache` par fauran fail, kabhi retry nahin. `continue-on-error`, job chhorna ya test band karna mana. Official cases ka `curl` pehle se `--retry 3` hai; use waisa rehne do.
3. Tests: (a) `--from-dir` mein ghalat hash wali file par `cause: hash` aur exit 5, aur wrapper ne dobara koshish nahin ki; (b) network band (`unshare --net`) par `cause: network`; (c) cause line mein koi raasta ya farzi `XX00TEST` value nahin (Test 6 jaisa).
4. Report mein: wajah ka saboot (agar dobara na mile to saaf likho "wajah pakki nahin hui, yeh haalat ab log mein dikhegi").

## P0-04: Wazahat Aur BT Map (Commit `feat`)

**Claude ki files (P0-04a, merge ho chuki):** `rules-pack/explanations/peppol-3.0.22.toml` aur `rules-pack/bt-map/peppol-3.0.22.toml`, 22 fatal rules. Format aur har qaida [02-data-model "Contract"](../architecture/02-data-model.md#contract-p0-04-loader-isi-par-2026-12-15) mein. Kaunse rules aur kyun: [Claude ki report](../reports/claude-p0-04a-explanations-2026-12-15.md). In files ka matn tum nahin badloge; agar contract ka koi test Claude ki file par fail ho to wohi test rakho, unit ka baqi kaam karo, aur report mein finding likh kar ruko (Claude theek karega).

**Kaam:**

1. **rules-pack:** `serde` types `deny_unknown_fields` ke saath; `include_str!` se dono files (`profiles.toml` ke `explanations`/`bt_map` raaste se mel khati literal). Parse function `&str` lega taa-ke tests ghalat files se chal saken. Contract ki har row ka validation (khaali, multi-line, ASCII, had 80/200/200, `reviewed` ki shakal, `stylesheet` ka naam, BT/BG regex, list mein duplicate nahin, dono files ke keys ek, profile/version mel). Sirf `serde` aur `toml`; `rules_remain_a_data_only_crate` test pass rahe (date ke liye regex ya naya crate nahin, haath se check).
2. **core:** `Finding.explanation` ab `Option<Explanation { title, why, fix }>` (aaj `Option<()>`); `bt` sirf map se, map ki tarteeb mein. Mel sirf `rule_id` se; `rule_id: null` par kabhi wazahat nahin. Loader ek dafa (`OnceLock` ya jaisa), runtime fail = bug = panic ka mojooda mehfooz raasta (exit 3), naya error code nahin (02 ka "Load fail ka matlab").
3. **render:** JSON [02](../architecture/02-data-model.md) jaisa (`explanation` mein sirf `title`, `why`, `fix`). Text [05](../architecture/05-ui-design-system.md) jaisa: finding line mein BT (comma, bina space), phir teen lines `title`, `Why: …`, `Fix: …`; wazahat na ho to masked matn aur `(no explanation yet)`. Aakhri line mein `N of M findings explained` sahi ginti se.
4. **Golden files:** jin golden JSON/text mein ab 22 mein se koi rule aata hai unhein update karo, aur kam az kam yeh naye golden: ek finding wazahat ke saath (`PEPPOL-EN16931-R001`), ek bina wazahat ke (koi warning), ek BT list kai entries wali (`BR-CO-15`), ek khaali BT list wali (`PEPPOL-EN16931-R008`), aur `rule_id: null` (schema error). Report mein har badli golden file ka naam aur wajah.
5. **CI `coverage` job (naya, paanchwan):** official archive pinned commit (`versions.lock.json` ka `peppol.commit`) se checkout ke bahar download (jaise `conformance`), phir standard library wali Python script (`scripts/p0_coverage.py`, nayi dependency nahin) jo jaanche: har ID official `rules/sch/CEN-EN16931-UBL.sch` ya `PEPPOL-EN16931-UBL.sch` mein, usi `stylesheet` mein jo file kehti hai, `flag="fatal"`; har BT/BG ya to `structure/syntax/ubl-invoice.xml` aur `structure/syntax/part/*.xml` mein us rule ke `Reference type="RULE"` wale element ka `BUSINESS_TERM` (comma wali qeemat ko tod kar), ya rule ke apne message mein likha; matn mein likha har `BT-n`/`BG-n` us rule ki map list mein; matn mein official message ka matn copy nahin; aur engine ki apni compiled XSLT (rules cache ki `xslt/*.xslt`, `<xsl:attribute name="id">` aur `flag`) mein bhi har ID `fatal` ke saath. Aakhir mein ginti print kare (kitni IDs, kitne BT). Script ke nakami tests: jaan boojh kar ghalat ID, warning wali rule, ghalat stylesheet, ghalat BT, copy kiya message; har par job fail (yeh tests local fixture TOML se, official file repo mein nahin). Claude ne yahi jaanch apni machine par chalayi aur sab pass hui (report dekho).
6. **Test 8** ([roadmap](../roadmap/phase-00-roadmap.md)) poora, har nakami row samet.

**Acceptance:** Test 8 aur `coverage` hare; Tests 1–7 dobara pass; golden aur privacy (Test 6) mein koi farzi value na nikle.

## P0-05: README, CI Misaal Aur Farzi Samples (Commit `docs` ya `chore`)

1. **Farzi samples** `examples/invoices/` mein, khud likhe hue (OpenPeppol ki examples se copy nahin, license `Pending`): `Example GmbH` jaise naam, `XX00TEST…` jaisa IBAN, aur aise farzi IDs jo Peppol ke check-digit rules (maslan `PEPPOL-COMMON-R040` GLN) par bhi pass hon, ya woh scheme chuno jis ka check-digit rule nahin. Kam az kam:
   - `pass-de-to-de.xml`: Germany se Germany, `DE-R-*` samet sab pass (exit 0).
   - `pass-cross-border.xml`: Germany se kisi aur EU mulk, pass.
   - Har wazahat wali rule (22) ka ek `fail-<rule-id>.xml`, jahan woh rule fatal aaye. Doosre rules bhi aa saken to report mein likho, lekin target rule zaroor aaye. `DE-R-*` wale DE se DE par.
2. **Test:** har sample ka nateeja test mein pakka: pass samples exit 0; har `fail-*` mein target ID ki finding `FATAL`, `explanation` maujood aur `bt` map jaisa. Yeh P0-04 ki wazahaton ka end-to-end saboot hai (22 mein se sirf 10 rules ke official unit cases hain).
3. **README.md** (English, kyunke public hai): kya hai aur P0 prototype hai (release nahin); kya support hai (sirf Peppol BIS 3.0.22 UBL Invoice) aur kya nahin; source se install `cargo install --git https://github.com/hafizahmedzia/invoicespan --tag <P0 tag> --locked invoicespan`; `ispan rules fetch peppol` (rules OpenPeppol se download hote hain, binary mein nahin, apni sharton par); `ispan check` text aur JSON; exit codes 0–5 ki table; masking aur `--show-values` sirf local terminal par; wazahat sirf fix ka ishara, tool invoice nahin badalta; samples par ek misaal. Har command README se copy kar ke saaf machine/container par chala kar dekho aur report mein nateeja.
4. **`examples/github-actions.yml`:** actions full SHA par pinned, `permissions: contents: read`, secrets nahin; Rust toolchain, `cargo install --git … --tag … --locked`, `ispan rules fetch peppol` (P0-03a ka retry tareeqa), `ispan check --format json` ek folder par, exit code se job ka nateeja. Apne `ci.yml` mein ek step/job jo yahi commands `examples/invoices/` par chalaye (misaal ka saboot). Yeh file sirf misaal hai; `production` mein kya jaye woh Release phase.
5. PRD ka hafta 3–4 ka saman (guide aur CI pilot) yahi hai, lekin kisi team ko bhejna nahin (license jawab ka intezar).

## P0-06: Poore Phase 0 Ka Aakhri Audit Aur Gap-Finder (Commit `docs`, code fix ho to `fix`)

1. **Har test dobara:** roadmap ke Tests 1–8 aur poori Break-It table, local aur CI dono; har ek ki ginti (kul, chale, pass, chhore wajah ke saath). Chhora test pass nahin gina jata.
2. **Docs bamuqabla code:** har architecture doc (01–05), PRD 03–04, roadmap aur AGENTS.md files ko code se milao: har error code, exit code, JSON field, text line, flag, CI job, Break-It row. Har farq ek finding `P0X-01`… (Blocker / Important / Minor), file aur line ke saath.
3. **Hal:** jahan docs wazeh hon aur code ghalat, code theek karo aur test jodo (isi unit mein, report mein likho). Jahan docs ghalat ya do docs takraayen, finding likho, docs mat badlo; Claude theek karega.
4. **Done (Phase 0)** ki har shart ki tick ya wajah; CI ke paanchon jobs ka aakhri tag par hara run.
5. Report ke aakhir mein owner ke liye Roman Urdu khulasa: Phase 0 mukammal hai ya nahin, kaunse findings Claude ke liye, kya `Pending` (OpenPeppol license, demand test, upstream issue #57). `handoff.md` ki aakhri line: agar Claude ke liye findings hon to "Claude P0-06 findings ka hal kare", warna "Phase 0 mukammal; owner ka agla faisla".

## Pakka Rahe

- `einvoice-validator = "=0.4.0"`, `default-features = false, features = ["fetch"]`; dependencies sirf D-03 ki list.
- Exit codes, nateeja ka silsila, masking, `--show-values` ki shart, panic ka raasta: jaise P0-02 aur P0-03 mein bane.
- Java nahin, invoice ka network par jaana nahin, disk par copy nahin, logs/panic mein invoice data nahin.
- Wazahat sirf ishara; koi code invoice nahin badalta.
