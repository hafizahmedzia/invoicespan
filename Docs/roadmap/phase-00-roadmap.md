Document Status: In Use (owner ne P0 manzoor kiya, 2026-12-14). [Master roadmap](master-roadmap.md) ke taabe.

# Phase 0 — Demand Prototype (P0)

**Maqsad:** 30 din ke demand test ke hafta 3–4 ke liye chhota tool: German developer apni Peppol invoice check kare aur har aam fatal error ki saaf wazahat paye ([PRD](../prd/01-prd.md) section 3).
**Bahar:** compare, support report, XRechnung, EN16931, CII, Credit Note, web, API, release/install.
**Branch:** `development`. Har unit ka apna commit aur tag, `0.0.8` se.

| Unit | Kaun | Kya | Chhoota hai | Acceptance | Depend |
| --- | --- | --- | --- | --- | --- |
| P0-00 | Codex | Gap Finder `architecture` aur `phase` ek report mein, **poore docs** par: product design, ADR 1–4, PRD 01–05, architecture 00–05, roadmap, brief, root aur layer AGENTS.md; aapas ke takraao, chhooti cheezein, toote silsile (product design → PRD → architecture → roadmap → tests) | Sirf report | `Docs/reports/codex-p0-gap-finder-<date>.md`; Blockers Claude theek kare; phir owner code ki haan de | D-01–D-08 (ho chuke) |
| P0-01 | Codex (owner ki code wali haan ke baad) | Workspace, `rust-toolchain.toml`, `versions.lock.json`, `deny.toml`, `clippy.toml` (disk par likhna mana), CI workflow, khaali crates jo build hon | Root, teeno crates, `.github/workflows/ci.yml` | `cargo fmt/clippy/test/deny` hare; CI hara; actions SHA par | P0-00 |
| P0-02 | Codex | Engine slot, einvoice adapter, `rules fetch`/`list`, `check` (file, folder, stdin), verdicts, exit codes, batch, JSON schema v0, text render (wazahat ke baghair) | `core`, `cli`, `rules-pack/profiles.toml` | Neeche "Tests"; conformance job: official 3.0.22 unit cases par ghalat PASS 0 | P0-01 |
| P0-03 | Codex | Masking, `--show-values`, panic hook, disk-write guard, privacy test | `core/mask.rs`, `cli/main.rs` | Privacy aur Break-It tests | P0-02 |
| P0-04 | Codex | Explanations aur BT map ka loader, report mein jorna, coverage ginti | `rules-pack`, `core/explain.rs`, render | Har wazahat wali finding par title/why/fix; baqi par "no explanation yet"; ginti sahi | P0-02 |
| P0-04a | Claude | ~20 fatal rules ki wazahat aur BT map (`explanations/peppol-3.0.22.toml`, `bt-map/…`) | `rules-pack` ki data files | Har rule ID asal; fix sirf ishara | P0-04 ka format |
| P0-05 | Codex | GitHub Actions misaal (`examples/github-actions.yml` ya README ka hissa), root `README.md` (P0 ka istemal), aakhri audit | `README.md`, `examples/` | Misaal farzi samples par chalti hai; report aur handoff | P0-03, P0-04, P0-04a |

## Tests (P0-02 se P0-05)

- **Golden:** farzi valid invoice → `PASS`, exit 0; ek fatal → `FAIL`, exit 1; sirf warning → `PASS`, exit 0.
- **Exit codes:** har code 0–5 ka kam az kam ek end-to-end test; batch precedence (maslan PASS + FAIL + UNSUPPORTED → 4; INCOMPLETE + FAIL → 3).
- **JSON:** har JSON output schema v0 se valid; stdout par sirf JSON.
- **Cross-check:** jahan mukammal jaanch ho, hamara PASS/FAIL aur `einvoice_validator::Report::verdict()` ek jaise.
- **Break-It:**
  - 25 MiB file → `INPUT_ERROR` (`TOO_LARGE`), memory phati nahin.
  - Non-UTF-8, BOM, UTF-16 → sahi parhe ya saaf `INPUT_ERROR`; panic nahin.
  - DOCTYPE / XXE / billion laughs → `INPUT_ERROR`, koi network ya file access nahin.
  - 300 level nesting → `INPUT_ERROR` (`TOO_DEEP`).
  - Folder mein symlink loop aur symlink → follow nahin, ruke nahin.
  - File beech run mein mit jaye → us file ka `INPUT_ERROR`, baqi chalen.
  - Khaali folder → exit 2.
  - Cache mein kharab file / hash na mile → exit 5 (`RULES_CORRUPT`).
  - Offline `rules fetch` → exit 5, purana cache salamat.
  - Do `rules fetch` ek saath → dono ke baad cache `ready` aur sahi.
  - `rules fetch` beech mein maar do (kill) → aadha cache nahin; `rules list` `missing` ya purana `ready`.
  - Credit Note, CII, anjaana root → `UNSUPPORTED` (exit 4).
  - `--profile peppol@3.1.0` → exit 4 wajah ke saath; `--profile xyz` → exit 2.
- **Privacy (P0-03):** farzi invoice jis mein pehchani values (maslan `ZZ-SECRET-IBAN-0001`) hon, us par ghalti waali findings; text, JSON, stderr aur panic output mein yeh values nahin; run ke baad temp folder aur cache mein invoice ka koi hissa nahin.
- **Fixtures:** sirf farzi data (`Example GmbH`, ghalat-format IBAN jaise `XX00TEST…`); OpenPeppol files repo mein nahin, conformance job unhein pinned commit se download kare.

## Done (Phase 0)

Sab units ke acceptance; CI hara; Console Definition of Done; Codex report `Docs/reports/codex-p0-build-<date>.md` (Roman Urdu: kya bana, checks, risks); handoff ki aakhri line agla agent.
