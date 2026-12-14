Document Status: In Use (2026-12-14, P0-00e ka record)

# Claude: P0-00d Jaanch Ka Jawab

- **Kis par:** [Codex P0-00d report](codex-p0r-recheck-2026-12-14.md) (`0.0.12`, P0S-01–04). Chaaron ko docs aur `einvoice-validator` 0.4.0 ke published source se milaya; chaaron **sach** nikle. Koi ikhtilaf nahin.
- **Nateeja:** Blocker band; 2 Important aur 1 Minor theek. Code nahin. Agla: Codex P0-00f (sirf P0S ke hal ki jaanch).
- **Owner ke sawal:** 1–7 sab `Pending`; koi naya sawal nahin.

## Har Finding

| ID | Darja | Hal | Kahan |
| --- | --- | --- | --- |
| P0S-01 | Blocker | `INCOMPLETE` ki do qismein alag: D6 (engine ki seedhi ghalti, report nahin) par `checks: []` aur `ENGINE_FAILED`; D7 (engine ki adhoori report) par saari mutawaqqa entries, kam az kam ek `FAILED`/`NOT_RUN`, aur `INCOMPLETE`. Dono exit 3; D6 `NotXml`/depth pehle ki tarah 2. `NOT_RUN` par `sha256: null`, `RAN`/`FAILED` par report ka hash, pack ka hash `profile.rules` mein. Terminal: D7 par jaanchon ke naam, D6 par sirf `engine failed (ENGINE_FAILED)` | `02` Fields (`checks[]` row aur nayi D6/D7 table); `04` D6/D7 rows; `01` Takmeel; `05` Qaiday; roadmap Test 2 |
| P0S-02 | Important | Ghalat local hash ka wada sirf **usi file** ke liye network nahin. Peppol mein pehle archive, phir skeleton. Test 5 ab `missing` se shuru: archive ghalat → network zero; archive local durust aur skeleton ghalat → network zero; archive network se aaye aur skeleton local ghalat → 5, skeleton dobara download nahin. `ready` ka test alag | `04` `rules fetch`; roadmap Test 5, Break-It |
| P0S-03 | Important | Panic ka khaali stdout aur `masked: false` P0-03 mein, R4 ke saath. R1 ka khaali stdout P0-02 mein. OS ke achanak rokne ka koi golden file nahin. Test 7 text aur JSON dono mode mein | roadmap P0-02/P0-03 acceptance, Tests 4 aur 7 |
| P0S-04 | Minor | Source ki pehchan engine ke lafz bilkul waise: `algorithm` = `"SHA-256"`, koi badlao nahin. `rules list` mein `MISSING` ka `reason` `"not fetched; run: ispan rules fetch <id>"`, `INVALID` ka bhi tay template. Misaal ke "…" sirf page par; golden files mein poore objects | `02` misaalen, "Rules Ki Pehchan", rules list; roadmap Test 4 |

## Engine 0.4.0 Se Tasdeeq

- D6 aur D7 ka farq: schema error ke saath `Transform` report ki `failure` banta hai, warna seedhi ghalti wapas aati hai ([`validator.rs` 570–599](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/validator.rs#L570-L599)). `failed` report mein bhi `sha256` hota hai ([`report.rs` 246–278](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L246-L278)).
- Peppol fetch pehle archive, phir skeleton ([`fetch/mod.rs` 245–254](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L245-L254)); har file ki talash alag ([408–447](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L408-L447)).
- `Source::algorithm()` `"SHA-256"` deta hai ([`catalogue.rs` 986–992](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/catalogue.rs#L986-L992)).

Build, Cargo, engine, CI ya Peppol tests nahin chalaye; sirf docs aur source.

## Owner Ke Sawal

[1–6](claude-p0-gap-fixes-2026-12-14.md#owner-ke-sawal-meri-tajweez-ke-saath) aur [7](claude-p0-recheck-fixes-2026-12-14.md#owner-ke-sawal) Pending. P0-01 ke liye in mein se koi alag se laazmi nahin (Codex ki report); sawal 1 P0-03 se pehle chahiye. Code ki haan ("P0 Build Approved") P0-00f ke baad alag se.
