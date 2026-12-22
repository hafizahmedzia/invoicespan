Document Status: Locked ("Product Baseline v1 — Locked", owner, 2026-12-22; [ADR-008](../decisions/ADR-008-cli-v1.md)). Badalna sirf owner ki haan se.

# Page Inventory

CLI ke "pages" output ki shakal hain ([product design](00-product-design.md) section 9). UI screen V1 mein nahin; wazahat pages neeche, web checker ke pages baad ke phase mein. Output ke qaiday: [05-ui-design-system](../architecture/05-ui-design-system.md).

| PG | Kya | Flows | P0 | Label |
| --- | --- | --- | --- | --- |
| PG-01 | `check` ki text report (terminal) | UF-02, UF-04, UF-05 | Haan | `Approved` |
| PG-02 | JSON report (schema v0) | UF-03 | Haan | `Approved` |
| PG-03 | Version compare report | UF-06 | Nahin | `Approved` |
| PG-04 | Support report (redacted) | UF-07 | Nahin | `Approved` (V1, ADR-010) |
| PG-05 | `rules` list, fetch (aur V1 mein update, use) | UF-01, UF-08 | Haan (list, fetch) | `Approved` |
| PG-06 | Help aur error messages | UF-01, UF-02 | Haan | `Approved` |

## Wazahat Pages (W0)

Static site, invoice upload nahin ([ADR-009](../decisions/ADR-009-web-ka-stack.md)). Yeh hissa 2026-12-22 ko joda gaya; site pehle se isi tarah bani hui hai.

| PG | Kya | Raasta |
| --- | --- | --- |
| PG-20 | Search aur har rule ki list | `/` |
| PG-21 | Ek rule: masla, wajah, har format ka fix | `/rules/<rule-id>/` |
| PG-22 | Install guide, README ki commands se | `/install/` |
| PG-23 | Page nahin mila | `404` |
| PG-24 | Fonts ke licenses | `/licenses.txt` |
| PG-25 | Privacy: site aur `ispan` data ke saath kya karte hain, rabta | `/privacy/` |
