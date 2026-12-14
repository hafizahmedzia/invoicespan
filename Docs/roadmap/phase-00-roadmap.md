Document Status: In Use (owner ne P0 manzoor kiya, 2026-12-14; gap-finder P0G-01–18 ke baad). [Master roadmap](master-roadmap.md) ke taabe.

# Phase 0 — Demand Prototype (P0)

**Maqsad:** 30 din ke demand test ke hafta 3–4 ke liye chhota tool: German developer apni Peppol invoice check kare aur har aam fatal error ki saaf wazahat paye ([PRD](../prd/01-prd.md) section 3 aur 4).
**Bahar:** compare, support report, XRechnung, EN16931, CII, Credit Note, web, API, public release, doosra engine, Java.
**Branch:** `development`. Har unit ka apna commit aur us waqt ka agla khaali tag.
**Code ki shart:** owner "P0 Build Approved" ([Docs README](../README.md#kaunsi-file-faisla-karti-hai)), P0-00b ke baad.

## Units

| Unit | Kaun | Kya | Acceptance | Depend |
| --- | --- | --- | --- | --- |
| P0-00 | Codex | Gap Finder poore docs par | Ho chuka (`0.0.8`, 18 findings) | — |
| P0-00a | Claude | 18 findings ka hal docs mein | [Claude ki report](../reports/claude-p0-gap-fixes-2026-12-14.md); Blockers band | P0-00 |
| P0-00b | Codex | Dobara jaanch: sirf P0G-01–18 ke hal aur un se nikle naye takraao | Koi khula Blocker nahin; report | P0-00a |
| P0-01 | Codex | Workspace, `rust-toolchain.toml`, `versions.lock.json`, `deny.toml` (per-crate exceptions), `clippy.toml` (disk-write mana), CI `checks` aur `fetch-smoke` | CI hara; report mein dependency graph, features, crate checksum, license record (P0G-06/14); `fetch-smoke` fail ho to ruk kar owner (D-02) | P0-00b, owner haan |
| P0-02 | Codex | Profiles (3 qismein), rules load/fetch/list, input (D1–D5), engine adapter, takmeel, verdicts, exit codes, **masking**, JSON v0 (golden files), text render (wazahat ke baghair), CI `conformance` | Neeche Tests 1–5; har error code ka test | P0-01 |
| P0-03 | Codex | Panic (`catch_unwind`, hook), `--show-values` ki had, disk guard, CI `privacy` | Tests 6–7 | P0-02 |
| P0-04 | Codex | Explanations aur BT map loader, report mein jorna, coverage ginti | Test 8; tab tak sirf test fixtures mein farzi rows | P0-02 |
| P0-04a | Claude | ~20 fatal rules ki wazahat aur BT map. Pehla round: engine test ke mutation nateeje (aarzi). Doosra round: demand test hafta 2 ke masle | Har ID asal; fix sirf ishara; Claude ki branch, Codex merge aur agla khaali tag; phir CI `coverage` | P0-04 ka format |
| P0-05 | Codex | README (source se install, P0 ka istemal), `examples/github-actions.yml`, farzi samples, aakhri audit | Misaal farzi samples par chalti hai; pinned source se pehla run; report aur handoff | P0-03, P0-04a |

## Tests

1. **Rule ki satah (`conformance`):** [01-system-architecture](../architecture/01-system-architecture.md#testing-ke-do-darje-p0g-01) darja 1: sirf Invoice cases; kul, chale, chhore (wajah), ghalat pass 0, ghalat reject 0.
2. **Poori file:** darja 2: PASS, FAIL, warning-only PASS, XSD-only FAIL, XSD + stylesheet failure → INCOMPLETE 3, finding bina rule ID ke, R001 case jahan rule theek magar file FAIL.
3. **Nateeja ka silsila:** [04-api-contracts](../architecture/04-api-contracts.md#nateeja-ka-silsila-exit-code-kaise-tay-hota-hai) ki har row (R2–R6, D1–D8) aur "Misalein" table, akele aur ikatthe; inputs ki tarteeb badal kar wahi exit aur summary.
4. **JSON:** har haalat ka golden file; summary documents se dobara gini; R1 par stdout khaali; `rules list` JSON.
5. **Rules aur fetch (network band kar ke bhi):** pehli fetch; `ready` par fetch (network nahin, 0); `missing` + offline (5); `--from-dir` adhoora (5); cache `invalid` (5, `RULES_CORRUPT`); version mismatch (5); do fetch saath (aakhir mein `ready`); fetch ko beech mein maar do (aadha pack `ready` nahin); cache folder par likhne ki ijazat nahin (5). `check` kabhi network nahin.
6. **Privacy (`privacy`):** farzi pehchani values (lambi, 1–2 character wali, file ke naam mein, XSD error wali value) → stdout, stderr, JSON, panic output aur disk (temp, cache) mein nahin; `--show-values` pipe/CI mein exit 2.
7. **Panic:** child process mein jaan boojh kar panic: stderr par sirf generic line, stdout khaali, exit 3, koi payload ya backtrace nahin.
8. **Wazahat:** wazahat wali finding par title/why/fix; BT sirf map se; baqi par masked matn aur "no explanation yet"; duplicate ID ya ghalat profile wali file load fail; ginti sahi.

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

**Fixtures:** sirf farzi data (`Example GmbH`, `XX00TEST…` jaisa IBAN). OpenPeppol files repo mein nahin.

## Done (Phase 0)

Sab units ke acceptance; CI ke paanch jobs hare; Console Definition of Done; Codex report `Docs/reports/codex-p0-build-<date>.md` (Roman Urdu); handoff ki aakhri line agla agent.
