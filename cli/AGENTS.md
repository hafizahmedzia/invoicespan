# AGENTS.md — cli (`invoicespan`, binary `ispan`)

Root [AGENTS.md](../AGENTS.md) ke qaiday yahan dobara nahin.

## Scope Aur Parhai

- Arguments (clap), core ko bulana, stdout/stderr par likhna, exit code, panic hook.
- Parho: [04-api-contracts](../Docs/architecture/04-api-contracts.md), [05-ui-design-system](../Docs/architecture/05-ui-design-system.md), [04-user-flows](../Docs/prd/04-user-flows.md).

## Stack

Rust; `clap` (derive). Dev: `assert_cmd`, `predicates`, `tempfile` (sirf tests). Versions `versions.lock.json` se.

## Code Ki Jagah

`src/main.rs` sirf wiring aur panic hook; `src/commands/check.rs`, `src/commands/rules.rs`. End-to-end tests `tests/` mein; fixtures core ke `tests/fixtures/` se ya yahan ki `tests/fixtures/` (sirf farzi).

## Contract

- Commands, flags aur exit codes bilkul 04-api-contracts jaise; badalna ho to pehle doc aur ADR.
- JSON mode mein stdout par sirf JSON. Progress aur errors stderr par.
- Exit code sirf `RunReport::exit_code()` se, ya CLI ke apne errors (argument → 2, panic → 3).

## Security

- Panic hook mein payload ya backtrace nahin; sirf generic message aur exit 3.
- Masked mode mein kisi output mein file ka raasta nahin, sirf `#n` ([03-security](../Docs/architecture/03-security-architecture.md#file-ka-naam-p0r-01); `Approved`, [ADR-005](../Docs/decisions/ADR-005-p0-owner-faisle.md) F-07).
- `--show-values` aur R4 sirf P0-03 mein. Shart (stdout aur stderr dono terminal, `CI` set na ho; warna exit 2) `Approved` hai ([ADR-005](../Docs/decisions/ADR-005-p0-owner-faisle.md) F-01); P0-03 phir bhi P0-02 ke baad.
- Poora kaam `catch_unwind` mein; panic par stdout khaali, exit 3.
- Koi network call `rules fetch` aur `rules update` ke ilawa nahin.
- Windows par rang nahin (wajah `src/commands/check.rs` mein).

## Checks Aur Docs

Root AGENTS.md ke Commands. Naya flag ya command: `04-api-contracts.md` aur `04-user-flows.md` usi commit mein.
