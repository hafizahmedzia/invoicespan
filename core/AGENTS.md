# AGENTS.md — core (`invoicespan-core`)

Root [AGENTS.md](../AGENTS.md) ke qaiday yahan dobara nahin.

## Scope Aur Parhai

- Library: profile aur default version (tareekh ya `rules use`), engine slot, einvoice adapter, input, verdict aur exit code, do versions ka farq, masking, wazahat jorna, text aur JSON render.
- Parho: [01-system-architecture](../Docs/architecture/01-system-architecture.md), [02-data-model](../Docs/architecture/02-data-model.md), [03-security-architecture](../Docs/architecture/03-security-architecture.md), [03-business-rules](../Docs/prd/03-business-rules-state-machines.md).

## Stack

- Rust (edition 2024, toolchain `rust-toolchain.toml`). Dependencies sirf [ADR-004](../Docs/decisions/ADR-004-p0-prototype.md) D-03 ki list; versions `versions.lock.json` se.
- `einvoice-validator` sirf `src/engine/einvoice.rs` mein import ho; baqi code sirf `ValidationEngine` trait jaanta hai.

## Code Ki Jagah

`src/engine/` (trait, adapter, aur `policy.rs`: scenario aur `INFO` ka qaida), `src/profile.rs`, `src/selection.rs` (`rules use` ki file), `src/compare.rs`, `src/input.rs`, `src/verdict.rs`, `src/mask.rs`, `src/location.rs` (raaste; anjaane naam `*`, fehrist `src/names.txt` se), `src/explain.rs`, `src/report.rs`, `src/render/`. Tests: unit tests isi file ke `mod tests` mein, fixtures `tests/fixtures/` (sirf farzi invoices).

## Contract

- `check()` kabhi panic nahin karta aur hamesha `RunReport` deta hai; har document ka ek verdict.
- Koi `println!`, `std::process::exit`, clap ya terminal ka code nahin; output strings lautao.
- Jo jaanch mukammal na chale woh `PASS` kabhi nahin (BR-01). Engine ke naye error variants (`#[non_exhaustive]`) `ENGINE_FAILED` (exit 3) mein.
- Har run aur document [04-api-contracts](../Docs/architecture/04-api-contracts.md#nateeja-ka-silsila-exit-code-kaise-tay-hota-hai) ke marahil se, ek hi jagah; pehli rukawat hi nateeja.
- Engine ka error ya parser ka matn kabhi output mein nahin.

## Security

- Invoice sirf memory mein; runtime code mein disk par likhna mana (test se pakra jaye). Akeli chhoot `selection.rs`: sirf profile ke naam aur version, invoice ka kuch nahin.
- Naye rules pack ke messages invoice ki kaunsi value chhaapte hain, `scripts/p0_coverage.py` ki `INSERTED` list jaanchti hai; list barhani ho to pehle `src/mask.rs` dekho.
- Har output string masking se guzre; error messages mein invoice ka matn aur user ka file raasta nahin (sirf `#n`).
- `unwrap`/`expect` sirf tests mein (No Silent Shortcuts).

## Checks Aur Docs

Root AGENTS.md ke Commands. Report ya JSON ki shakal badle to `Docs/architecture/02-data-model.md` aur mutalliq golden files (`cli/tests/golden/`) usi commit mein. JSON Schema file nahin.
