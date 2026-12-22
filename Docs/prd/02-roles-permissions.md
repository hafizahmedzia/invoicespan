Document Status: Locked ("Product Baseline v1 — Locked", owner, 2026-12-22, chat; [ADR-008](../decisions/ADR-008-cli-v1.md)). Badalna sirf owner ki haan se. V1 mein koi naya role nahin; R1 ka naya haq: apne rules version ka chunao (`rules use`).

# Roles Aur Ikhtiyarat

V1 aur P0 mein login, accounts ya server nahin. Role istemal ka tareeqa hai; ikhtiyar user ki apni machine aur files tak ([product design](00-product-design.md) section 5).

| Role | Kya dekh sakta hai | Kya likh/badal sakta hai | P0 | Label |
| --- | --- | --- | --- | --- |
| R1 Developer | Apni invoices ki report; `--show-values` se apni machine par asal values | Apna rules cache (`rules fetch`); kuch aur nahin | Haan | `Approved` |
| R2 CI | JSON report (masked), exit code | Pipeline artifact; asal values kabhi nahin | Haan | `Approved` (maqsad: values sirf local, [product design](00-product-design.md) section 7); tareeqa neeche `Approved` (ADR-005 F-01) |
| R3 Support | Sirf redacted report jo R1 bheje | Kuch nahin | Nahin (V1: `--support-report`) | `Approved` |
| R4 Maintainer | Repo, CI, official test suites | Rules pack metadata, wazahatein, release (release sirf owner) | Haan (Codex, Claude) | `Approved` |

- 🆕 **`--show-values` ki had (tareeqa):** sirf jab stdout aur stderr dono terminal hon aur `CI` set na ho; warna exit 2 ([03-security](../architecture/03-security-architecture.md#--show-values)). `Approved` ([ADR-005](../decisions/ADR-005-p0-owner-faisle.md) F-01, owner 2026-12-14).
- 🆕 **File ka naam:** masked mode mein report mein raasta nahin, sirf `#n` ([03-security](../architecture/03-security-architecture.md#file-ka-naam-p0r-01)). `Approved` ([ADR-005](../decisions/ADR-005-p0-owner-faisle.md) F-07, owner 2026-12-14).
- `ispan` kabhi invoice kisi network address par nahin bhejta; network sirf `rules fetch` official source se.
