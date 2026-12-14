Document Status: Draft (P0 ki had tak, 2026-12-14).

# Roles Aur Ikhtiyarat

V1 aur P0 mein login, accounts ya server nahin. Role istemal ka tareeqa hai; ikhtiyar user ki apni machine aur files tak ([product design](00-product-design.md) section 5).

| Role | Kya dekh sakta hai | Kya likh/badal sakta hai | P0 | Label |
| --- | --- | --- | --- | --- |
| R1 Developer | Apni invoices ki report; `--show-values` se apni machine par asal values | Apna rules cache (`rules fetch`); kuch aur nahin | Haan | `Approved` |
| R2 CI | JSON report (masked), exit code | Pipeline artifact; `--show-values` mana | Haan | `Approved` |
| R3 Support | Sirf redacted report jo R1 bheje | Kuch nahin | Nahin (support report V1) | `Approved` |
| R4 Maintainer | Repo, CI, official test suites | Rules pack metadata, wazahatein, release (release sirf owner) | Haan (Codex, Claude) | `Approved` |

- 🆕 **`--show-values` ki had:** sirf jab stdout aur stderr dono terminal hon aur `CI` set na ho; warna exit 2 ([03-security](../architecture/03-security-architecture.md#--show-values)). `Candidate`, owner tasdeeq.
- `ispan` kabhi invoice kisi network address par nahin bhejta; network sirf `rules fetch` official source se.
