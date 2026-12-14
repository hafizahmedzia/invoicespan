Document Status: In Use (14 December 2026)

# InvoiceSpan

Aakhri update 14 December 2026, Codex. [P0-00 ki report](../reports/codex-p0-gap-finder-2026-12-14.md) tayyar hai. Claude ki baari hai.

## Abhi Kahan Hain

InvoiceSpan public Large project hai. `0.0.6` aur `0.0.7` development mein merge aur tag ho chuke. `0.0.8` sirf report, status aur handoff hai. [Product design](../prd/00-product-design.md) Approved aur [ADR-004](../decisions/ADR-004-p0-prototype.md) D-01–08 Agreed hain. P0 ki PRD aur architecture Draft hain. Code shuru nahi hua.

## Agla Qadam

1. Claude taaza `development` se [report](../reports/codex-p0-gap-finder-2026-12-14.md) ke P0G-01 se 05 tak theek kare. Pehle se manzoor faisla badalna ho to owner se poochhe. P0G-06 se 15 tak har Important ka zimmedar aur unit roadmap mein darj kare.
2. Codex durustiyon ka milaan kare. Uske baad owner ki alag haan par P0-01. [Build brief](../briefs/codex-p0-build-2026-12-14.md) ka code wala hissa abhi ruka hai.

## Faisle Baqi

- Web checker aur API server ka license (tajweez: web open source, server AGPL-3.0).
- Peppol 3.1.0: `einvoice-validator` mein `format-integer()`; upstream [issue #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) post ho chuka, jawab ka intezar (ya hamara patch); 22 Feb 2027 se pehle.
- XRechnung 3.0.2, EN16931, CII aur Credit Note ka engine test (KoSIT site test machine se band thi; owner ki machine par).
- P0 ka code shuru karne ki haan: P0-00 gap-finder report ke baad (owner).
- CI mein `--show-values` rokna (`Candidate`).
- `production` mein `.github/workflows/` jaye ya nahin (Release phase).
- OpenPeppol rule files ki license (repo mein LICENSE nahin mili).
- Console mein `projects/invoicespan.md` banana.

## Tay Ho Chuka

- 2026-12-14, owner. ADR-004 ke D-01–D-08 "P0 Architecture Agreed" (Engineering Rules Locked, Console 0.2.11). Codex abhi code shuru nahin karega; pehle P0-00 poore docs par gap-finder.
- 2026-12-14, owner. Peppol 3.1.0 ka upstream [issue #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) apne account se post kiya.
- 2026-12-14, owner. "Product Design Approved" aur demand prototype (P0) banane ki ijazat ("Dono approved"). ADR-003 ke defaults (UNSUPPORTED, exit codes 0–5, masking) isi ke saath manzoor.
- 2026-12-14, owner. Product design ke sawal 1–9 manzoor: pehla user German ERP/billing developers; V1 English, German baad mein; sirf fix ka ishara; invoices kabhi save nahin; pehle 30 din ka demand test; sirf muft services aur apna server; issues shuru se, PRs Phase 1 ke baad; risk Medium; doosre mulk baad mein.
- 2026-12-14, owner. Engine: core mein slot, V1 mein `einvoice-validator`, Java sirf testing mein. [ADR-003](../decisions/ADR-003-v1-hadein.md) ke baad fallback ki jagah `UNSUPPORTED`. Apna engine baad mein.

- 2026-12-14, owner. Public Large repo. Kaam `development` par, test `staging` par aur live `production` par. Production deploy sirf owner karega.
- 2026-12-14, owner. Documentation ka sara kaam Claude ka, code ka sara kaam Codex ka. CLI command `ispan`.
- 2026-12-14, owner. Poora project abhi design hoga, build phases mein. Phase 1: core library, `ispan` CLI, rules pack. Baad mein: web checker (Astro, Cloudflare Pages) aur API server / hosted version (owner ka server). Database aur mobile layer nahin.
- 2026-12-14, owner. Sab open source; root license Apache-2.0 ([ADR-001](../decisions/ADR-001-public-open-source.md)).
- 2026-12-14, owner. Ek hi public repo, teen branches. Saara kaam aur docs `development` par; docs public hain aur owner ne yeh maana. `production` mein sirf code, `README.md`, `LICENSE` aur zaroori public files; `Docs/` aur workflow files kabhi nahin. Project mukammal hone par docs alag private repo mein le jaane ka faisla tab.
- 2026-12-14, owner. Claude apni alag branch par push karta hai; Codex use `development` mein merge karta hai.

## Kaam Baqi

- P0-04a: ~20 fatal rules ki wazahat aur BT map (Claude), Codex ke P0-04 format ke baad.
- Gap-finder ke baqi hisse: GF-07 compare ke option naam aur CI policy (Stage 7, `architect`, Codex); GF-08 install channels pakke (Roadmap); GF-10 wazahat wale fatal rules ki ginti (Stage 7; matn Claude, jorna Codex).
- Release se pehle privacy test aur license review (public binary mein kya jaye).
- Poori research reports repo se bahar rahein; sirf tasdeeq shuda nateeje aur sources product design mein.
- Pehli dafa `production` ke liye kaam ya prompt banate waqt "production mein docs nahin" wala qaida us mein likhna aur bheji jaane wali files ki list owner se manzoor karwana.

## Ho Chuka

- 14 December 2026, Codex. `0.0.6` / `d05986f` aur `0.0.7` / `f8e8db2` ki GitHub par tasdeeq ki. P0-00 mein 5 Blocker, 10 Important aur 3 Minor mile. Published 0.4.0 mein fetch ka source dekha. Koi build, install ya engine test nahi chalaya. P0-00 mein kisi PRD, architecture ya ADR ka matn nahi badla.
- 2026-12-14, Claude. D-01–D-08 ki manzoori aur issue #57 ADR-002/004, engine report, AGENTS.md, roadmap aur status mein darj; Codex brief mein P0-00 ka scope poore docs tak aur code ki rok.
- 2026-12-14, Claude. Product design `Approved` darj; PRD 01–05 aur architecture 00–05 (P0 ki had tak), ADR-004, core/cli/rules-pack AGENTS.md, root AGENTS.md ke commands, master aur phase-00 roadmap, Docs README, repo-map aur Codex ki P0 build brief.
- 2026-12-14, Codex. `0.0.5` merge aur tag ki tasdeeq, links aur secrets ki jaanch. Pichli report ki unit ginti 678 aur 715 mili. Engine runs dobara nahi chalaye. Rule pack ke hashes aur amli tasdeeq ab P0G-03 aur P0G-06 mein hain.
- 2026-12-14, Claude. Gap-finder GF-01 se GF-10: support table, engine ke paimane, engine test report, ADR-003 (Java ship nahin, `UNSUPPORTED`, exit codes 0–5, data masking, licenses alag), compare qaida, J6–J8 aur R4, demand prototype, wazahat coverage; ADR-001/002 status notes aur AGENTS.md boundaries.
- 2026-12-14, Codex. `0.0.2`–`0.0.4` merge aur tags; product design par `gap-finder quick` (10 kamiyan).

- 2026-12-14, Claude. Product design mein owner ke 10 jawab, engine ka faisla, roles, safar, edge cases, V1/baad mein/nahin aur kamyabi; ADR-002 aur ADR index; AGENTS.md mein risk Medium. Promaris (8,357) aur hupe1980 (338) ke farq Gemini ke haq mein durust kiye.

- 2026-12-14, Claude. Codex aur Gemini ki reports ka muqabla; aham daaway sources khol kar jaanche (Peppol 3.1.0 ki tareekhein aur 6 fatal rules, teen Rust validators, §27 UStG, XRechnung versions, CEN license). Gemini ki Peppol tareekhein ghalat nikleen. `00-product-design.md` mein research hissa, engine ki tajweez, 30 din ka demand test aur owner ke 10 sawal.

- 2026-12-14, Claude. Root `AGENTS.md` (Console template se), Apache-2.0 `LICENSE`, ADR-001 (ek repo, production mein sirf code) aur ADR index, paanch layer folders, khaali `README.md`, `versions.lock.json` aur `design.tokens.json` (`{}`), `.github/workflows/`, `docker/` aur `scripts/` ke `.gitkeep`, aur research brief. Secrets scan chala. Code, CI workflow aur Console ki project file is tabdeeli mein nahin.
- 2026-12-14, Codex. GitHub se local clone, teenon branches ki tracking aur tag check kiye. Docs ka structure Console ke Large project rules se milaya aur secrets scan kiya.

P0-00 report tayyar, Claude Blockers theek kare
