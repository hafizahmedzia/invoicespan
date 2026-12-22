Document Status: Locked ("Architecture Baseline v1 — Locked", owner, 2026-12-22, chat; [ADR-008](../decisions/ADR-008-cli-v1.md)). Badalna sirf owner ki haan se. P0 ka hissa (2026-12-14; gap-finder P0G-04/05/07/10/13 aur dobara jaanch P0R-01/03/04/06, P0S-01/02 ke baad). V1 mein network API nahin; yeh `ispan` CLI aur `invoicespan-core` ka contract hai. Hosted API Phase 5 tak mo'akhar ([ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md), owner 2026-12-17, `Deferred`); wazahat pages (Phase 2) aur browser checker (Phase 4, `Deferred`) bhi network API nahin.

# CLI Contract (P0)

## Commands

P0-03 mein `--show-values` ki shart [ADR-005 F-01](../decisions/ADR-005-p0-owner-faisle.md) se hai. [CLI tests](../../scripts/p0_contracts.py) ke saath [privacy tests](../../scripts/p0_privacy.py) terminal, pipe, file aur `CI` ke tamam mel jaanchte hain.

```text
ispan check <PATH>... --profile <ID[@VERSION]> [--format text|json] [--show-values] [--no-color]
ispan rules fetch <ID[@VERSION]> [--from-dir <DIR>]
ispan rules list [--format text|json]
ispan --version
ispan --help
```

- `--profile`: `peppol` (= default version 3.0.22) ya `peppol@3.0.22`. Lazmi (D-04).
- `--format`: default `text`.
- Rang tab band: `--no-color`, `NO_COLOR` env, ya stdout terminal na ho.
- Env: `ISPAN_RULES_DIR` (cache folder), `CI`, `NO_COLOR`.

## Profiles Ki Teen Qismein (P0)

`rules-pack/profiles.toml` ([02-data-model](02-data-model.md#rules-packprofilestoml)) teen qism batata hai:

| Qism | Misaal | Nateeja |
| --- | --- | --- |
| Supported | `peppol`, `peppol@3.0.22` | Check chalta hai |
| Maloom, unsupported | `peppol@3.1.0`, `xrechnung`, `xrechnung@3.0.2`, `en16931` | Run ruk jata hai, `NOT_SUPPORTED`, exit 4, wajah ke saath |
| Anjaana | `xyz`, `peppol@9.9`, `--profile` nahin | Run ruk jata hai, `BAD_ARGUMENT`, exit 2, supported list ke saath |

## Nateeja Ka Silsila (exit code kaise tay hota hai)

Har run in marahil se guzarta hai, upar se neeche. **Jis marhale par pehli rukawat aaye wahi nateeja**; is liye ek hi input ka hamesha ek hi code.

**Run ki satah** (ek dafa):

| # | Marhala | Rukawat | Code | Exit | Aage |
| --- | --- | --- | --- | --- | --- |
| R1 | clap argument parse (anjaana flag, flag ki value nahin) | clap error | — | 2 | Ruk. stdout khaali, stderr par clap ka message (JSON bhi nahin) |
| R2 | `--profile` nahin ya anjaana | `BAD_ARGUMENT` | run_error | 2 | Ruk |
| R3 | Profile maloom magar unsupported | `NOT_SUPPORTED` | run_error | 4 | Ruk (cache aur files nahin dekhe jaate) |
| R4 | `--show-values` jab ijazat nahin ([03-security](03-security-architecture.md#--show-values)). P0-03 se laagu | `SHOW_VALUES_NOT_ALLOWED` | run_error | 2 | Ruk |
| R5 | Ek hi run mein `-` do dafa | `BAD_ARGUMENT` | run_error | 2 | Ruk |
| R6 | Rules load: cache folder na bane | `RULES_MISSING` | run_error | 5 | Ruk |
| R6 | Rules load: pack `Missing` | `RULES_MISSING` | run_error | 5 | Ruk |
| R6 | Rules load: pack `Invalid` (kharab file, hash na mile) | `RULES_CORRUPT` | run_error | 5 | Ruk |
| R6 | Rules load: engine ka version profile se na mile | `RULES_MISMATCH` | run_error | 5 | Ruk |
| R7 | Inputs jama karna (neeche "Input") | Har input ki apni entry | — | — | Har document par D1–D8 |

Run ruke (R2–R6) to `documents` khaali, koi file nahin parhi jati, exit wahi code. Har haalat ka JSON: [02 "Har Haalat Ka JSON"](02-data-model.md#har-haalat-ka-json-p0r-03).

**Document ki satah** (har file/stdin, alag alag; ek ki rukawat doosron ko nahin rokti):

| # | Marhala | Rukawat | Verdict | Code | Exit |
| --- | --- | --- | --- | --- | --- |
| D1 | Parhna (had ke saath, neeche) | Parh na saka, mit gayi | `INPUT_ERROR` | `READ_FAILED` | 2 |
| D1 | | 20 MiB se zyada | `INPUT_ERROR` | `TOO_LARGE` | 2 |
| D2 | Encoding: sirf UTF-8 (BOM theek; XML declaration mein encoding na ho ya `UTF-8`) | UTF-16, doosri encoding, ghalat UTF-8 bytes | `INPUT_ERROR` | `UNSUPPORTED_ENCODING` | 2 |
| D3 | DOCTYPE | Document mein `<!DOCTYPE` | `INPUT_ERROR` | `DOCTYPE_NOT_ALLOWED` | 2 |
| D4 | XML parse (roxmltree, depth 256) | Kharab XML | `INPUT_ERROR` | `NOT_XML` | 2 |
| D4 | | Depth 257 ya zyada | `INPUT_ERROR` | `TOO_DEEP` | 2 |
| D5 | Root element aur namespace | Us profile mein na ho (P0 mein UBL `CreditNote` aur CII bhi), ya koi aur root/namespace | `UNSUPPORTED` | `NOT_SUPPORTED` | 4 |
| D6 | Engine validate | Engine ne report ke bajaye seedhi ghalti di ([01](01-system-architecture.md#engine-errors)); `checks: []` | `INCOMPLETE` | `ENGINE_FAILED` | 3 |
| D6 | | Engine ki `NotXml` ya depth ghalti; `checks: []` | `INPUT_ERROR` | `NOT_XML` / `TOO_DEEP` | 2 |
| D7 | Mukammal jaanch | Engine ne report di, magar koi stylesheet ya schema `FAILED`/`NOT_RUN` ([02](02-data-model.md#fields)) | `INCOMPLETE` | `INCOMPLETE` | 3 |
| D8 | Findings | Fatal ya schema error | `FAIL` | — | 1 |
| D8 | | Koi fatal nahin (warnings ho sakti hain) | `PASS` | — | 0 |

- D1–D5 hamara code engine se pehle karta hai, is liye DOCTYPE, encoding aur depth ka nateeja engine par munhasir nahin. Engine phir bhi inhein de (naya rawayya) to D6 ki mapping.
- D7 mein findings phir bhi report mein; verdict `INCOMPLETE` (BR-01).

**Run ka exit:** run ruka to us ka code; warna sab documents ka sab se bura code, 5 > 4 > 3 > 2 > 1 > 0. Kam az kam ek entry na ho (maslan sirf khaali folder) to bhi entry `EMPTY_INPUT` ki wajah se 2.

**Misalein (P0G-04 ke cases):**

| Input | Nateeja |
| --- | --- |
| `--profile` nahin | R2, exit 2 |
| `--profile xyz` | R2, exit 2 |
| `--profile xrechnung`, cache khaali | R3, exit 4 |
| `--profile peppol@3.1.0`, cache khaali | R3, exit 4 |
| `--profile peppol`, cache khaali, file CreditNote | R6, exit 5 |
| `--profile peppol`, cache ready, CreditNote | D5, exit 4 |
| Ghalat namespace wala `Invoice` | D5, exit 4 |
| DOCTYPE wali invoice | D3, exit 2 |
| Kharab XML + PASS file + CreditNote | 2, 0, 4 → exit 4 |

## Input

- `PATH` file ho to wahi; user ka diya hua symlink follow hota hai (user ki apni marzi).
- `PATH` folder ho to sirf us folder ki `*.xml` (chhote/bare harf ka farq nahin), andar ke folder nahin, folder ke andar ke symlinks follow nahin. Tarteeb: file naam ke bytes ke hisaab se.
- Folder parh na sake → folder ki ek entry, `READ_FAILED`. Folder mein koi `.xml` nahin → folder ki ek entry, `EMPTY_INPUT` (exit 2); baqi inputs chalte hain.
- `-` = stdin, naam `<stdin>`, ek run mein ek dafa.
- **Report mein pehchan (P0R-01):** masked mode mein entry ka raasta kahin nahin likha jata; har entry `#n` (1 se, isi tarteeb mein), JSON mein `input`. Asal raasta sirf `--show-values` par ([03](03-security-architecture.md#file-ka-naam-p0r-01)). stderr ke document messages bhi `#n` se.
- Inputs user ki di hui tarteeb se; ek document ek waqt mein (parallel nahin). Document ke bytes check ke baad chhor diye jate hain; sirf report rehti hai.
- Had: 20 MiB = 20,971,520 bytes tak theek; 20,971,521 `TOO_LARGE`. Parhte waqt hi had (had + 1 byte tak parh kar ruk), file aur stdin dono par. `Approved` ([ADR-005](../decisions/ADR-005-p0-owner-faisle.md) F-02, owner 2026-12-14).

## `check` Ka Output

- **text:** report stdout par ([05](05-ui-design-system.md)); run_error par stdout khaali aur stderr par `error:` aur `hint:` lines.
- **json:** R1 aur panic ke ilawa har haalat mein stdout par **ek** JSON object, aur kuch nahin; stderr khaali. Har haalat ki shakal sirf [02 "Har Haalat Ka JSON"](02-data-model.md#har-haalat-ka-json-p0r-03) mein; yahan dobara nahin.

## `rules fetch`

| Haalat | Kya hota hai | Exit |
| --- | --- | --- |
| Pack pehle se `Cached` (theek) | Network nahin; "already ready" | 0 |
| `Missing` ya `Invalid` | Engine ka fetch, **har source file alag** (engine 0.4.0 `fetch/mod.rs` `obtain`): (1) `--from-dir` mein woh file ho to wahi; us ka hash na mile to fetch **wahin ruk** jata hai aur **us file** ke liye network nahin. (2) Wahan na ho to engine ki pichli mukammal download, hash sahi ho to. (3) Warna network. Peppol mein tarteeb: pehle archive, phir skeleton; is liye archive network se aa chuka ho aur phir local skeleton ghalat nikle, yeh mumkin hai (P0S-02) | 0 kamyab, 5 `FETCH_FAILED` |
| Profile anjaana / unsupported | Kuch nahin | 2 / 4 |

- `--from-dir` sirf **tarjeeh** hai; network band hone ka wada nahin. Adhoora folder akela nakami ki wajah nahin: ghayab files pichli download ya network se aa sakti hain. Adhoora folder, koi pichli download nahin aur network band → 5.
- Kamyabi ka matlab: engine ka install mukammal aur `status` `Cached`.
- **Nakami par haalat (P0R-04):** aadha pack kabhi `Cached` nahin. Pichli haalat hamesha nahin rehti: engine `Invalid` pack ko do renames se badalta hai (purana `.old-…` mein, phir naya), is liye beech mein rukne par haalat `Missing` ho sakti hai. Dobara `rules fetch` se `Cached`. `Missing` par nakami → `Missing`.
- **`check` aur `fetch` alag:** `check` kabhi marammat nahin karta; `Invalid` par R6 `RULES_CORRUPT` 5 aur hint `ispan rules fetch`. Marammat sirf `rules fetch`.
- Do fetch ek saath: aakhir mein pack `Cached` aur theek; doosra command 0 de ya 5 (`FETCH_FAILED`, "try again"); dono 0 ka wada nahin.
- `FETCH_FAILED` par stderr ki `error:` aur `hint:` ke baad `cause:` mein sirf `network` (agar maloom hon to HTTP status aur pehchana host), `hash`, `source` ya `cache` hota hai. Raasta ya engine ka matn nahin. CI sirf `network` par 30 aur 60 second ke baad dobara chalati hai, kul teen koshishein.
- Progress stderr par; aakhri line stdout par. P0 mein `--format json` nahin.

## `rules list`

Har profile ki ek row: id, version, haalat (`ready`, `missing`, `invalid`, `unsupported`), cache folder, aur `ready` par rules ki pehchan. Kabhi network nahin. Exit 0; cache folder tay na ho sake to 5 (JSON mein `cache_dir: null` aur `run_error`). JSON: [02-data-model](02-data-model.md#rules-list-json).

## Exit Codes

[ADR-003](../decisions/ADR-003-v1-hadein.md), `Approved`; matlab nahin badla, sirf upar ka silsila tay hua.

| Code | Kab |
| --- | --- |
| 0 | Sab documents `PASS` (warnings samet); `rules fetch`/`list` kamyab |
| 1 | Kam az kam ek `FAIL`, aur is se bura kuch nahin |
| 2 | Argument, input, encoding, DOCTYPE, kharab XML, khaali folder, values ki ijazat nahin |
| 3 | `INCOMPLETE`, engine failure, panic |
| 4 | Unsupported profile, version ya document type |
| 5 | Rules nahin, kharab, version mismatch, fetch fail |

## Panic Aur Crash

- `main` poora kaam `std::panic::catch_unwind` mein chalata hai; panic hook default message chhapne nahin deta.
- Panic par: stderr par sirf `internal error in ispan <version>; please report` (payload, location, backtrace nahin), stdout par kuch nahin (aadha JSON nahin, JSON mode mein bhi), exit 3.
- Release profile `panic = "unwind"` (abort nahin).
- **Had:** stack overflow, out-of-memory ya signal se process ruk jaye to Rust use pakar nahin sakta; tab exit code OS ka (maslan 134/139), output adhoora ho sakta hai. Yeh kabhi 0 nahin, is liye CI fail hoga. `Pakka` (Rust docs).

## Library API (`invoicespan-core`, P0)

```rust
pub fn load_profile(spec: &str) -> Result<Profile, RunError>;            // R2, R3
pub fn load_rules(profile: &Profile, rules_dir: Option<&Path>) -> Result<Rules, RunError>; // R6
pub fn check(rules: &Rules, inputs: &[Input], opts: &CheckOptions) -> RunReport;           // R7, D1–D8
pub fn list_rules(rules_dir: Option<&Path>) -> RulesList;
pub fn fetch_rules(profile: &Profile, rules_dir: Option<&Path>, from_dir: Option<&Path>) -> Result<RulesInfo, RunError>;
pub fn render_text(report: &RunReport, color: bool) -> String;
pub fn render_json(report: &RunReport) -> String;
impl RunReport { pub fn exit_code(&self) -> u8 }
```

- Ek hi public check function: `check`. Naam Codex behtar rakh sakta hai, lekin har marhala (R2–R7, D1–D8) ek hi jagah.
- `CheckOptions.show_values`: library caller ki zimmedari; CLI R4 ka qaida lagati hai.
- P0 mein library ka API stable nahin (`0.0.x`).

## P0 Mein Nahin

Version compare, `rules update`/`use` aur support report: neeche V1. Doosra engine: baad mein.

## V1: Naye Commands

`Approved` ([ADR-008](../decisions/ADR-008-cli-v1.md)). P0 ke commands waise hi.

```text
ispan check <PATH>... --profile <ID[@VERSION]> [--compare <VERSION|next>] [--fail-on-next] [--support-report] …
ispan rules update [<ID>]
ispan rules use <ID[@VERSION]>
```

| Command | Kya karta hai | Exit |
| --- | --- | --- |
| `--compare 3.1.0` | Dono versions par jaanch aur farq. `next` = agla version jis ki lazmi tareekh abhi aani hai | Sirf base version se |
| `--fail-on-next` | Sirf `--compare` ke saath; dono mein se bura code | 5 > 4 > 3 > 2 > 1 > 0 |
| `--support-report` | `check` ki report ki jagah support report ([02](02-data-model.md#support-report)): sirf ginay hue fields, hamesha masked. `--format` dono. Run ruk jaye to bhi stdout par, taa-ke woh bhi bheji ja sake. `--show-values` ke saath R1, exit 2 | `check` jaisa hi |
| `rules update` | Is `ispan` ko maloom har supported version laata hai (`<ID>` ho to sirf us ke). Pehle se `ready` pack ko nahin chhoota. **Naye versions internet se khud nahin dhoondta:** naya version naye `ispan` ke saath aata hai, kyunke us ke hash aur jaanch pehle hamari taraf hoti hai | 0; koi ek bhi fail ho to 5, baqi phir bhi mukammal |
| `rules use peppol@3.0.22` | Chunao likhta hai. Pack fetch na hua ho to bhi likhta hai, aur `rules fetch` ka ishara deta hai | 0; anjaana 2; unsupported 4; likh na sake 5 |
| `rules use peppol` | Chunao hatata hai; wapas tareekh wala default | 0 |

`rules fetch peppol` wohi version laata hai jo `check` us waqt chunega. `xrechnung` aur `en16931` KoSIT ke ek hi package se hain: ek laao to doosra bhi `ready`.

Profiles ki qismein V1 mein: supported `peppol` (3.0.22, 3.1.0), `xrechnung` (3.0.2), `en16931` (1.3.16); maloom magar unsupported `zugferd` (exit 4); baqi anjaane (exit 2).

## V1: Naye Marhale

P0 ka silsila wahi; yeh marhale jorte hain:

| # | Marhala | Rukawat | Code | Exit |
| --- | --- | --- | --- | --- |
| R2 | `--compare` us hi version se, purane version se, `next` jab agla na ho, ya `--fail-on-next` akela | `BAD_ARGUMENT` | run_error | 2 |
| R2a | `rules use` ki file kharab, ya us ka version ab supported nahin | `RULES_SELECTION` | run_error | 5 |
| R3 | `--compare` ka version maloom magar unsupported | `NOT_SUPPORTED` | run_error | 4 |
| R6 | Compare ka pack `Missing`/`Invalid`/mismatch | P0 wale codes, message mein us version ka naam | run_error | 5 |
| D5 | Document ki qism profile ke kisi rule set mein nahin (maslan CII `peppol` par) | `NOT_SUPPORTED` | `UNSUPPORTED` | 4 |
| D6a | XRechnung ka scenario nahin mila, ya aam EN16931 wala mila | `PROFILE_MISMATCH` | `FAIL` | 1 |

- R2a sirf tab jab `--profile` mein version na likha ho; warna file nahin parhi jati.
- D6a engine ki report ke baad aur D7 se pehle. Engine khud ghalti de to D6 (`INCOMPLETE`), kyunke tab scenario ka pata nahin.

### Library API

`load_profile(spec, today, selection)`; `check` ko `CheckOptions.compare: Option<&Rules>` aur `fail_on_next`; naye `update_rules`, `use_rules`. API V1 mein bhi stable nahin (crates.io baad mein).
