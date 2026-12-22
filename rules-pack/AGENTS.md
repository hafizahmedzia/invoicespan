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
- `profiles.toml`: engine ke pins se milakar. V1 (2026-12-22) mein owner ke kehne par code bhi Claude ne likha; Codex jaanchta hai.

## Qaiday

- Bahar ke rule files (Schematron, XSLT, OpenPeppol tests) yahan kabhi commit nahin (license `Pending`, ADR-003). Asal rule ka matn copy nahin; apni zaban.
- Wazahat sirf fix ka ishara; invoice badalne ka code nahin.
- Har rule ID asal rule set mein ho aur har fatal rule ki wazahat ho (`scripts/p0_coverage.py`); khaali field nahin.
- Ek rule ki shart aur daira do versions mein ek jaisa ho to matan bhi ek jaisa. XRechnung ke matan mein Peppol ka zikr nahin.

- Jis rule ki shart hamesha sach ho us par `active = false`. Shart `count(…) = 1` ho to matan kami aur dohrane, dono haalat par sahi ho.
- `contract-cases.toml` ke kharab namoone Rust aur `web/` dono parhte hain; qaida badle to namoona bhi.
- Fix ka matan badle to `scripts/v1_fixes.py` ka case dobara dekho, agar ho.

## Checks Aur Docs

Root AGENTS.md ke Commands. Format badle to `02-data-model.md` usi commit mein.
