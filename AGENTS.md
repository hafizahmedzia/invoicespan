# AGENTS.md — InvoiceSpan

## Project

- **What:** Open-source toolkit jo e-invoices check karta hai aur validation errors saaf zaban mein samjhata hai. Phase 1: Rust core library, `ispan` CLI aur rules pack (Peppol BIS 3.0, XRechnung, EN16931).
- **Project Type:** Large, 2 branches (`development`, `production`; owner, 2026-12-22, [ADR-011](Docs/decisions/ADR-011-do-branches.md)).
- **Risk:** Medium (owner, 2026-12-14). Invoices mein karobari data hota hai; CLI, wazahat pages (Phase 2) aur baad ka koi bhi browser ya hosted version (Phase 4 aur 5, `Deferred`, [ADR-007](Docs/decisions/ADR-007-phases-ki-nayi-tarteeb.md)) invoices kabhi save nahin karega.
- **Customer / Decision Owner:** Hafiz Ahmed Zia (own product).
- **Repo:** `hafizahmedzia/invoicespan` (public, open source; [ADR-001](Docs/decisions/ADR-001-public-open-source.md)).
- **Console File:** `/Users/ahmedzia/lab/Console/all-projects/invoicespan.md`
- **Project Docs:** `Docs/README.md`
- **Shared Setup:** `/Users/ahmedzia/lab/Console/AGENTS.md` aur Console `skills/`: `project-workflow` (bare project ke liye us ki `large-projects.md`), `github-workflow`, `engineering-standards`; code se pehle `design-gate`, har feature par `build-gate`, release se pehle `release-check`; naya masla `lessons-learned` mein.
- **Language:** Jawab Roman Urdu mein; code, commands, paths aur identifiers asal shakal mein.

## Layers

P0 ka dhancha aur versions Stage 7 par tay ho kar ban chuke (0.0.25): structure [01-system-architecture](Docs/architecture/01-system-architecture.md), exact versions `versions.lock.json`. Baqi layer (`web/`) ka andar ka structure apne phase par tay hoga.

| Layer | Folder | Kaam | Build |
| --- | --- | --- | --- |
| Core library | `core/` | Invoice parhna, rules chalana, har error ki saaf wazahat | V1 bana (Phase 1) |
| CLI | `cli/` | `ispan` command, terminal aur CI ke liye | V1 bana (Phase 1) |
| Rules pack | `rules-pack/` | Profiles, wazahat aur BT map (Peppol 3.0.22 aur 3.1.0, XRechnung 3.0.2, EN16931; UBL aur CII); code se alag versions | V1 bana (Phase 1) |
| Engine ki copy | `vendor/` | `einvoice-validator` 0.4.0 aur `einvoice-xpath-eval`, sirf Peppol 3.1.0 ke patch ke saath ([ADR-008](Docs/decisions/ADR-008-cli-v1.md) V1-A); haath se nahin badalna | V1 bana (Phase 1) |
| Web | `web/` | Static site: wazahat pages (W0); browser checker (W1) baad mein | W0 bana (Phase 2), public nahin; Phase 4 W1 `Deferred` |
| Hosted API | `server/` (khaali) | Owner ka server, sirf jab demand barhe ([ADR-007](Docs/decisions/ADR-007-phases-ki-nayi-tarteeb.md)); naam sirf `server/`, `api/` nahin | Phase 5 `Deferred` |

Database aur mobile layer nahin.

## Read First

- Yeh file → `Docs/repo-map/handoff.md` → `Docs/README.md` → `Docs/repo-map/00-repo-overview.md` → `Docs/repo-map/01-source-of-truth.md` → `Docs/repo-map/status.md` → mutalliq PRD/architecture owner → nearest layer `AGENTS.md` → jin files par kaam hai.
- **Layer Rules:** `core/AGENTS.md`, `cli/AGENTS.md`, `rules-pack/AGENTS.md`, `web/AGENTS.md` (abhi khaali; `server/AGENTS.md` bhi khaali, koi layer nahin).
- Har task par sab kuch parhna zaroori nahin; sirf woh jo task ko chahiye.

## Stack

- **Choices:** Core aur CLI Rust mein (1.100.1, edition 2024); wazahat pages Astro static site, Cloudflare Pages par (Phase 2). Phases: 0 P0, 1 CLI V1, 2 wazahat pages, 3 Release, 4 browser checker (`Deferred`), 5 hosted API (`Deferred`) ([ADR-007](Docs/decisions/ADR-007-phases-ki-nayi-tarteeb.md)). Hosted API ka stack Phase 5 par tay hoga. Tafseel `Docs/architecture/` aur ADR mein.
- **Exact Versions:** `versions.lock.json` akela owner; manifests aur lockfiles us ke mutabiq.
- **New Dependency:** Sirf wazeh zaroorat aur owner ki manzoori se. Har dependency ka license project license ke saath chalna chahiye.
- **Engineering Rules:** Locked (Console 0.2.11) (owner, 2026-12-14; [ADR-004](Docs/decisions/ADR-004-p0-prototype.md) D-08). CLI par login, API, database, files, email aur mobile ke hisse `Not applicable`.
- **Dhancha (manzoor, bana):** Cargo workspace; `core/` → `invoicespan-core`, `cli/` → `invoicespan` (binary `ispan`), `rules-pack/` → `invoicespan-rules` ([01-system-architecture](Docs/architecture/01-system-architecture.md)). Engine `einvoice-validator` 0.4.0 (`default-features = false`, `fetch`), `vendor/` ki patch wali copy se (ADR-008 V1-A); Peppol 3.0.22 aur 3.1.0, XRechnung 3.0.2, akela EN16931. Sab exact versions aur commits `versions.lock.json` mein.

## Architecture Boundaries

- Secrets code, docs ya commits mein kabhi nahin. Har credential ki asal value sirf Infisical mein; Dokploy mein sirf aam settings aur `${{vault...}}` references (Console `skills/docker-setup`).
- Database aur app ke ports public nahin; bahar se raasta Cloudflare Tunnel ya Access se.
- Repo public hai: asal invoices, asal logon ya companies ka data, IBAN, VAT IDs ya customer files repo, tests, docs, issues aur reports mein kabhi nahin. Jin companies se rabta hua un ki list bhi nahin; woh sirf private Console mein (owner, 2026-12-22). Tests sirf banaye hue ya official sample invoices se.
- Rules pack mein bahar se aaye rules (Schematron waghera) sirf unke license ki tasdeeq ke baad, source aur version ke saath. Har cheez apni license par; binary mein bahar ke rules Pending ([ADR-003](Docs/decisions/ADR-003-v1-hadein.md)).
- User ko Java kabhi ship nahin; jo profile engine ke paimane poore na kare woh `UNSUPPORTED`. CLI invoice kisi hosted service ko khud nahin bhejega.
- Invoice data: default report mein hassas values masked, koi temp copy disk par nahin, logs aur crash reports mein invoice ka matn nahin (ADR-003).

## Commands

- **Test Ki Jagah (owner, 2026-12-16):** Har test aur build pehle OrbStack container mein; jo wahan na chal sake woh owner ko bata kar. Copy, build cache aur test data `~/Documents/<tool>/<kaam>/` mein (Codex, Claude, Antigravity apne apne folder mein); data volume ya database mitane se pehle owner se poocho. Poora rule: Console `AGENTS.md` → "Test, Build Aur Disk".
- **Run Locally:** `cargo run -p invoicespan -- rules fetch peppol`, phir `cargo run -p invoicespan -- check <file.xml> --profile peppol`.
- **Checks (Quality Gates, har commit se pehle):**
  - `cargo fmt --all --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
  - `cargo deny check`
  - `python3 scripts/check_versions.py`, `python3 scripts/check_vendor.py`, `python3 scripts/check_docs.py`
- **Conformance (CI job, aur engine ya rules badlein to local):** Peppol 3.0.22 aur 3.1.0 ke official unit tests pinned commits se, aur XRechnung ka KoSIT validator se muqabla (`scripts/v1_xrechnung.py`, Java sirf yahan); ghalat pass, ghalat reject, ghalat darja aur adhoore case 0 ([01-system-architecture](Docs/architecture/01-system-architecture.md#testing-ke-do-darje-p0g-01-p0r-02)).
- **Wazahat:** matan ya rules badlein to `scripts/p0_coverage.py` (har fatal rule ki wazahat, sirf official BT, asal elements, "bilkul ek" wale rules) aur `scripts/v1_fixes.py` (fix ke qadam chala kar). Engine ka schema badle to `scripts/v1_names.py --write`.
- **Binaries:** `.github/workflows/release-build.yml`, sirf us tag par jis ka commit `release:` se shuru ho (baqi tags par skip; haath se sirf tab jab file default branch mein ho); jaanche hue archives ek din ke artifacts mein, release khud nahin banata. Shaya karna sirf owner ki haan par ([phase-03](Docs/roadmap/phase-03-release-tayyari.md)).
- **Secrets Scan:** `gitleaks git . --redact` push se pehle (aur CI mein).

## Environments

| Environment | Server | Branch / Trigger | URL |
| --- | --- | --- | --- |
| Local | MacBook (OrbStack) | — | Pending |
| Production, CLI | GitHub Releases | Haath se, sirf owner ki haan par | `https://github.com/hafizahmedzia/invoicespan/releases` |
| Production, website | Cloudflare Pages (`invoicespan`) | Haath se, jaanche hue tag ki `web/dist` ([Deploy](Docs/roadmap/phase-02-roadmap.md#deploy-w0-02)) | `https://invoicespan.ahmedzia.cc` |

crates.io par release `Pending`.

## Project Rules

- **Kaam Ki Taqseem (owner, 2026-12-14):** Documentation ka sara kaam Claude karta hai; code ka sara kaam Codex. Dono ek doosre ka kaam jaanchte hain.
- **Agents Ka Silsila:** Kaam `Docs/briefs/` ki brief se diya jata hai, report `Docs/reports/` mein, aur `Docs/repo-map/handoff.md` ki aakhri line agle agent ka ishara (Console Large Project Rules → Agent Rules).
- **Research Reports:** Poori research reports repo se bahar rehti hain; sirf tasdeeq shuda nateeje aur sources `Docs/prd/00-product-design.md` mein.
- Code Structure (700 / 1,000 lines), Definition of Done aur No Silent Shortcuts Console `skills/project-workflow/SKILL.md` se laagu hain.

## Docs Update

- Har task ke baad Console Large Project Rules ka "Post-Task Audit": sirf mutalliq `Docs/` owners aur `Docs/repo-map/status.md`; jis technical doc ki `.owner.md` maujood ho, woh bhi usi commit mein. Nayi `.owner.md` sirf owner ke kehne par.
- **Handoff (lazmi):** Jis turn mein kaam hua ya owner ne faisla diya, jawab se pehle `Docs/repo-map/handoff.md` update karo: kya hua, kya tay hua, kya baqi. Secrets nahin.

## Git

- **Commit:** `<type>: <wazahat> (vX.Y.Z)`; types `docs`, `feat`, `fix`, `chore`, `release`.
- **Tag:** Usi commit par annotated tag `X.Y.Z` (bina `v`); published tag move ya overwrite nahin.
- **Naam (owner, 2026-12-22):** Commit, tag aur PR par sirf owner: `Hafiz Ahmed Zia <246515321+hafizahmedzia@users.noreply.github.com>`. `Co-Authored-By`, `Generated with` ya kisi tool (Claude, Codex, koi bhi) ki line kabhi nahin.
- **Branches:** Kaam aur test `development` par, live `production`. GitHub ki default branch `production` hai, is liye clone ke baad pehle `git switch development`. Koi aur branch nahin (ADR-011).
- **Safety:** Force push nahin; secrets commit nahin; khatarnak commands sirf owner ki manzoori se.
- **Production Actions:** Jo push, tag ya workflow production badal sakta ho, woh production kaam hai; sirf owner ki manzoori se.
- **Production Mein Docs Nahin (owner, 2026-12-14):** `production` branch mein sirf code, `README.md`, `LICENSE` aur zaroori public files jayengi. `Docs/` folder aur workflow ki files (handoff, briefs, reports, `AGENTS.md` files) `production` mein kabhi nahin jayengi. Pehle code se pehle `production` mein kuch nahin. Jo agent pehli dafa `production` ke liye kaam ya prompt tayyar kare, woh yeh qaida us mein likhe aur bheji jaane wali files ki list owner se manzoor karwaye.
- **Docs Abhi Public (owner, 2026-12-14):** Repo public hai, is liye `development` par `Docs/` sab ko nazar aate hain; owner ne yeh maana hai. Project mukammal hone par docs ko alag private repo mein le jaane ka faisla tab hoga.
- **Full Rules:** Console `skills/github-workflow/SKILL.md`.

## Done

- Kaam tab "done" hai jab Console Definition of Done poori ho, aur aakhri report Roman Urdu mein ho: kya badla, kaunse checks chale ya nahin chale, aur kya risk baqi hai.
