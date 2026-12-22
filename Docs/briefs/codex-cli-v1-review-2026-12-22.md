Document Status: In Use (2026-12-22)

# Brief: CLI V1 Ki Jaanch

- **Kis Ke Liye:** Codex
- **Likha:** Claude, 2026-12-22
- **Branch:** `development` (owner ne 2026-12-22 ko jaanch se pehle merge karwaya, [ADR-011](../decisions/ADR-011-do-branches.md)). CLI ka diff: `git diff 53883a1 1850718`. Jaanch `development` ke taaza commit par, apni copy mein.
- **Manzoori:** owner, 2026-12-22 (chat): is kaam ka code Claude ne likha, Codex merge se pehle jaanchta hai. [ADR-008](../decisions/ADR-008-cli-v1.md), [ADR-010](../decisions/ADR-010-cli-v1-poora.md) (support report, EN16931 akela, CII) aur dono Baseline v1 `Locked`.
- **Report:** [claude-cli-v1-2026-12-22](../reports/claude-cli-v1-2026-12-22.md). Units aur "pura kab": [phase-01 roadmap](../roadmap/phase-01-roadmap.md).

## Kaam

Sirf jaanch. Code, TOML ya docs khud mat badlo; findings `Docs/reports/codex-cli-v1-review-<tareekh>.md` mein likho (ID, saboot, asar, darja `Blocker` / `Important` / `Minor`). Claude theek karega.

### 1. Sab se pehle yeh saat sawal

Ghalat `PASS` sab se bura nateeja hai. Har sawal ka jawab code padh kar aur khud chala kar do:

1. Kya kisi raaste se adhoori jaanch, anjaana flag, ya na chalne wali stylesheet `PASS` ban sakti hai? (`core/src/verdict.rs`, `core/src/engine/einvoice.rs`, `core/src/engine/policy.rs`)
2. XRechnung ka scenario aur darja KoSIT jaisa hai? Khaas kar `INFO`: kya koi asal fatal rule `INFO` ya warning ban sakta hai? (`policy.rs`, `scripts/v1_xrechnung.py`)
3. `--compare` mein kya doosre version ki nakami chhup sakti hai, ya exit code ghalat side se aa sakta hai? (`core/src/compare.rs`, `core/src/verdict.rs`)
4. `rules use` ya `rules update` beech mein ruke, ya file kharab ho, to kya `check` chupke se doosra version chun sakta hai? (`core/src/selection.rs`, `core/src/profile.rs`, `scripts/v1_rules.py`)
5. Kya naam, pata, IBAN, VAT ID ya file ka naam kisi masked output, error, notice ya cache ki file mein aa sakta hai? (`core/src/mask.rs`, `scripts/p0_privacy.py`) CII par khaas: kya koi private value `TradeParty`, account ya card ke dabbe se bahar bhi hoti hai?
6. Support report mein invoice ki koi value, file ka naam ya anjaana element naam aa sakta hai? (`core/src/support.rs`, `core/src/location.rs`, `scripts/v1_support.py`)
7. CII file par galti se UBL ke rules, scenario ya wazahat lag sakti hai, ya ulta? Kya `en16931` ka `PASS` kahin XRechnung ya Peppol ka `PASS` lagta hai? (`rules-pack/profiles.toml`, `core/src/engine/einvoice.rs`)

### 2. Vendor patch

- `python3 scripts/check_vendor.py`: `vendor/` = crates.io ke packages + `vendor/peppol-3.1.0.patch`. Sirf patch parho.
- Peppol 3.1.0 ke SHA-256 (`versions.lock.json`, patch) hum ne khud liye hain. Official release se khud utaar kar milao.

### 3. Wazahatein (2,333)

UBL: Peppol 3.0.22 420, 3.1.0 548, XRechnung 348, EN16931 281. CII: XRechnung 401, EN16931 335. EN16931 ki dono files XRechnung wali files ke rules ka hissa hain aur matan bilkul wahi (2026-12-22 ko milaya, farq 0), is liye XRechnung parhna dono parhna hai: 1,717 alag jaanchne wali.

Roadmap ka qaida: har batch ka kam az kam 10%, aur har woh wazahat jis ka fix element batata hai, asal rule se milao. Ek bhi ghalat ho to poora batch wapas.

- Machine ki jaanch: `ISPAN_RULES_DIR=<cache> python3 scripts/p0_coverage.py <BASE>`; `<BASE>` ki tayyari `ci.yml` ke `coverage` job jaisi. Yeh ID, stylesheet, BT, elements ke raaste, Invoice/Credit Note ka farq, aur official matn ki naqal dekhti hai. Matlab nahin dekhti.
- Asal shart hamare matan ke saath parhne ke liye: usi command ke aage `--show peppol@3.1.0 'PEPPOL-EN16931-R2'` (profile, phir rule IDs ka regex). Output mein official rules ka matn hai: repo, report ya GitHub par mat chhoro.
- **CII sab se naya aur sab se kam parha gaya hissa hai.** 280 rule IDs UBL jaise hain magar element alag; `BR-51` aur `BR-53` ki shart bhi alag. `--show xrechnung@3.0.2 '^CII-'` dono format saath dikhata hai.
- Khaas dhyan: `VATEX-*` codes, mulkon wale rules (DK, IT, NL, NO, SE, GR, IS, DE), aur 3.1.0 ke 120 "exactly one" rules (R141–R276).
- Pakka nahin: `GR-R-001-1`, `-4`, `-6`, `-7` (Greek number ke hisson ke naam). Report ka "Jo pakka nahin" dekho.

- **Pages wali session ne do baatein pakri, tasdeeq karo:** (1) CII ke `BR-O-13` aur `BR-O-14` ka title aur fix allowance aur charge dono ka hai, magar `why` sirf ek ka. (2) Peppol 3.1.0 mein 58 jagah do ya teen rules ka matn bilkul ek jaisa hai (maslan `R141` aur `R210`): kya un ki shart bhi ek hai?

### 4. Checks khud chalao

Har cheez OrbStack container mein (Console "Test, Build Aur Disk"): Quality Gates, conformance (dono Peppol), `scripts/v1_xrechnung.py` (Java sirf yahan), `ci.yml` ke baqi scripts. Ek check ko jaan boojh kar torh kar dekho ke woh pakadta hai (maslan ek wazahat hatao, `policy.rs` mein ek fatal ko `INFO` karo).

### 5. Docs

README ke commands jaise likhe hain waise chalte hain? `Docs/architecture` aur asal output ek jaise hain? `Locked` files mein V1-10 tak sirf misaal aur ginti badli; V1-11 se V1-13 ka daaira ADR-010 ke mutabiq likha gaya. Dekho ke is ke ilawa koi faisla to nahin badla.

## Jaanch Ke Baad (owner ki haan se)

1. Version aur tag: Phase 1 `0.1.0`, commit `1850718`. README aur `examples/github-actions.yml` mein `--tag 0.1.0` likha hai; Codex ki findings ke baad naya tag bane to dono badlo.
2. Wazahat pages (`web/`) bhi `rules-pack/` ki TOML parhte hain: TOML badle to `web/` ke checks bhi chalao. Un ki jaanch ki apni [brief](codex-w0-review-2026-12-22.md) hai.
3. `gitleaks git . --redact`, phir push, phir saare GitHub CI jobs. `xrechnung` GitHub par pehli dafa chalega, baqi jobs badal chuki hain. Un ke qadam local container mein pass hain (report).
4. Tag ke baad README ka install command aur `examples/github-actions.yml` tag se chalao; CI misaal ko checkout se chalati hai.
5. `release-build` version ke tag ke push par khud chalta hai (haath se nahin: default branch `production` hai): paanch platforms. Windows aur macOS Intel wahin pehli dafa chalenge. Yeh kuch shaya nahin karta; artifact ya release ka step mat jorna. Release ka raasta alag kaghaz mein: [release ki tayyari](../roadmap/phase-03-release-tayyari.md); us ki jaanch bhi is brief ka hissa hai (files ki list, licenses, rollback).

## Mana

- OpenPeppol, CEN ya KoSIT ki koi file repo, binary, report ya artifact mein nahin.
- Push, tag, `production` aur GitHub Release owner ki alag haan ke baghair nahin. (Release ab OpenPeppol ke jawab ka intezar nahin karti: ADR-010 B. Jawab nahin aaya; "ijazat mili" kahin mat likhna.)
- Upstream par PR, issue ya comment, aur kisi team se rabta, owner ki alag haan ke baghair nahin.
- Tests sirf farzi ya official sample invoices se.
