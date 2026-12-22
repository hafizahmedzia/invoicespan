Document Status: In Use (2026-12-22)

# Brief: CLI V1 Ki Jaanch (Merge Se Pehle)

- **Kis Ke Liye:** Codex
- **Likha:** Claude, 2026-12-22
- **Branch:** `claude/cli-v1`, `development` ke `53883a1` se. Is brief ke waqt push nahin hui; owner ki haan ke baad dekhein. Is se pehle yehi folder: `~/Documents/Claude/invoicespan-cli-v1`.
- **Manzoori:** owner, 2026-12-22 (chat): is kaam ka code Claude ne likha, Codex merge se pehle jaanchta hai. [ADR-008](../decisions/ADR-008-cli-v1.md) aur dono Baseline v1 `Locked`.
- **Report:** [claude-cli-v1-2026-12-22](../reports/claude-cli-v1-2026-12-22.md). Units aur "pura kab": [phase-01 roadmap](../roadmap/phase-01-roadmap.md).

## Kaam

Sirf jaanch. Code, TOML ya docs khud mat badlo; findings `Docs/reports/codex-cli-v1-review-<tareekh>.md` mein likho (ID, saboot, asar, darja `Blocker` / `Important` / `Minor`). Claude theek karega.

### 1. Sab se pehle yeh paanch sawal

Ghalat `PASS` sab se bura nateeja hai. Har sawal ka jawab code padh kar aur khud chala kar do:

1. Kya kisi raaste se adhoori jaanch, anjaana flag, ya na chalne wali stylesheet `PASS` ban sakti hai? (`core/src/verdict.rs`, `core/src/engine/einvoice.rs`, `core/src/engine/policy.rs`)
2. XRechnung ka scenario aur darja KoSIT jaisa hai? Khaas kar `INFO`: kya koi asal fatal rule `INFO` ya warning ban sakta hai? (`policy.rs`, `scripts/v1_xrechnung.py`)
3. `--compare` mein kya doosre version ki nakami chhup sakti hai, ya exit code ghalat side se aa sakta hai? (`core/src/compare.rs`, `core/src/verdict.rs`)
4. `rules use` ya `rules update` beech mein ruke, ya file kharab ho, to kya `check` chupke se doosra version chun sakta hai? (`core/src/selection.rs`, `core/src/profile.rs`, `scripts/v1_rules.py`)
5. Kya naam, pata, IBAN, VAT ID ya file ka naam kisi masked output, error, notice ya cache ki file mein aa sakta hai? (`core/src/mask.rs`, `scripts/p0_privacy.py`)

### 2. Vendor patch

- `python3 scripts/check_vendor.py`: `vendor/` = crates.io ke packages + `vendor/peppol-3.1.0.patch`. Sirf patch parho.
- Peppol 3.1.0 ke SHA-256 (`versions.lock.json`, patch) hum ne khud liye hain. Official release se khud utaar kar milao.

### 3. Wazahatein (1,315: 420 + 548 + 347)

Roadmap ka qaida: har batch ka kam az kam 10%, aur har woh wazahat jis ka fix element batata hai, asal rule se milao. Ek bhi ghalat ho to poora batch wapas.

- Machine ki jaanch: `ISPAN_RULES_DIR=<cache> python3 scripts/p0_coverage.py <BASE>`; `<BASE>` ki tayyari `ci.yml` ke `coverage` job jaisi. Yeh ID, stylesheet, BT, elements ke raaste, Invoice/Credit Note ka farq, aur official matn ki naqal dekhti hai. Matlab nahin dekhti.
- Asal shart hamare matan ke saath parhne ke liye: usi command ke aage `--show peppol@3.1.0 'PEPPOL-EN16931-R2'` (profile, phir rule IDs ka regex). Output mein official rules ka matn hai: repo, report ya GitHub par mat chhoro.
- Khaas dhyan: `VATEX-*` codes, mulkon wale rules (DK, IT, NL, NO, SE, GR, IS, DE), aur 3.1.0 ke 120 "exactly one" rules (R141–R276).
- Pakka nahin: `GR-R-001-1`, `-4`, `-6`, `-7` (Greek number ke hisson ke naam). Report ka "Jo pakka nahin" dekho.

### 4. Checks khud chalao

Har cheez OrbStack container mein (Console "Test, Build Aur Disk"): Quality Gates, conformance (dono Peppol), `scripts/v1_xrechnung.py` (Java sirf yahan), `ci.yml` ke baqi scripts. Ek check ko jaan boojh kar torh kar dekho ke woh pakadta hai (maslan ek wazahat hatao, `policy.rs` mein ek fatal ko `INFO` karo).

### 5. Docs

README ke commands jaise likhe hain waise chalte hain? `Docs/architecture` aur asal output ek jaise hain? Is kaam mein `Locked` files mein sirf misaal aur ginti badli: `02-data-model.md` (golden ki ginti), `05-ui-design-system.md` (compare ki misaal ki shakal).

## Merge Par (owner ki haan ke baad)

1. Version aur tag: Phase 1 `0.1.0` se. README aur `examples/github-actions.yml` mein `--tag 0.1.0` likha hai; tag alag ho to dono badlo, warna install command toot jayegi.
2. Saath wali branch `claude/w0-wazahat-pages` bhi `rules-pack/` ki TOML parhti hai (`schema = 1`, nahin badla). `web/`, `design.tokens.json` aur `ADR-009` us ki hain.
3. `gitleaks git . --redact`, phir push, phir saare GitHub CI jobs. `conformance`, `xrechnung` aur `coverage` GitHub par pehli dafa chalenge.
4. `gh workflow run release-build.yml --ref development`: paanch platforms. Windows aur macOS Intel wahin pehli dafa chalenge. Yeh kuch shaya nahin karta; artifact ya release ka step mat jorna.

## Mana

- OpenPeppol, CEN ya KoSIT ki koi file repo, binary, report ya artifact mein nahin. Bahari pilot aur public release OpenPeppol ke jawab tak nahin.
- Upstream par PR, issue ya comment, aur kisi team se rabta, owner ki alag haan ke baghair nahin.
- Tests sirf farzi ya official sample invoices se.
