# AGENTS.md — rules-pack (`invoicespan-rules`)

Root [AGENTS.md](../AGENTS.md) ke qaiday yahan dobara nahin.

## Scope Aur Parhai

- Profiles ka metadata (`profiles.toml`), wazahatein (`explanations/`), rule → BT map (`bt-map/`), aur in ko parhne ka chhota Rust code.
- Parho: [02-data-model](../Docs/architecture/02-data-model.md), [product design](../Docs/prd/00-product-design.md) section 10 (wazahat coverage).

## Stack

Rust; sirf `serde` aur `toml`. Files `include_str!` se binary mein.

## Code Ki Jagah

`profiles.toml`, `explanations/<profile>-<version>.toml`, `bt-map/<profile>-<version>.toml`, `src/lib.rs`.

## Kaun Kya Likhe

- Wazahat ka matn (`title`, `why`, `fix`) aur BT map: Claude. Codex sirf format aur loader; matn badalna ho to Claude ko brief.
- `profiles.toml`: Codex, engine ke pins se milakar.

## Qaiday

- Bahar ke rule files (Schematron, XSLT, OpenPeppol tests) yahan kabhi commit nahin (license `Pending`, ADR-003). Asal rule ka matn copy nahin; apni zaban.
- Wazahat sirf fix ka ishara; invoice badalne ka code nahin.
- Har rule ID asal rule set mein ho (conformance test); khaali field nahin.

## Checks Aur Docs

Root AGENTS.md ke Commands. Format badle to `02-data-model.md` usi commit mein.
