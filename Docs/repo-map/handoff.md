Document Status: Draft

# InvoiceSpan

Aakhri update 2026-12-14, Claude: Codex `gap-finder quick` ki 10 kamiyan product design, ADR-003 aur engine test report mein hal, `0.0.5`, branch `claude/project-thread-mwgmve` par. Codex merge kare aur tag `0.0.5` lagaye.

## Abhi Kahan Hain

[InvoiceSpan](https://github.com/hafizahmedzia/invoicespan) public Large project hai. Kaam `development` par hai; `0.0.4` tak `development` mein merge aur tag; `0.0.5` abhi `claude/project-thread-mwgmve` par. Kickoff skeleton mukammal: root [AGENTS.md](../../AGENTS.md) bhara hua, Apache-2.0 `LICENSE`, [ADR-001](../decisions/ADR-001-public-open-source.md), aur paanch layers ke folder (`core/`, `cli/`, `rules-pack/`, `web/`, `server/`) khaali `AGENTS.md` ke saath. Baqi skeleton files khaali hain. [Product design](../prd/00-product-design.md) Draft hai aur poora likha gaya: research, owner ke 10 jawab, [ADR-002](../decisions/ADR-002-engine-slot.md) (engine slot), [ADR-003](../decisions/ADR-003-v1-hadein.md) (unsupported, exit codes, data, licenses), [engine test](../reports/engine-test-2026-12-14.md), support table, roles, safar J1–J8, V1, prototype aur kamyabi. Marhala: Stage 3, approval se pehle.

## Agla Qadam

Owner [product design](../prd/00-product-design.md) parh kar "Product Design Approved" kahein, ya ADR-003 ke defaults (UNSUPPORTED, exit codes, masking) badlein. Saath hi demand prototype (P0) ki alag manzoori aur upstream `einvoice-validator` issue post karne ki ijazat ka faisla.

## Faisle Baqi

- Web checker aur API server ka license (tajweez: web open source, server AGPL-3.0).
- Peppol 3.1.0: `einvoice-validator` mein `format-integer()` (upstream issue owner ki ijazat se, ya hamara patch); 22 Feb 2027 se pehle.
- XRechnung 3.0.2, EN16931, CII aur Credit Note ka engine test (KoSIT site test machine se band thi; owner ki machine par).
- Demand prototype (P0) banane ki manzoori.
- OpenPeppol rule files ki license (repo mein LICENSE nahin mili).
- Engineering Rules ki manzoori (Stage 7).
- Console mein `projects/invoicespan.md` banana.

## Tay Ho Chuka

- 2026-12-14, owner. Product design ke sawal 1–9 manzoor: pehla user German ERP/billing developers; V1 English, German baad mein; sirf fix ka ishara; invoices kabhi save nahin; pehle 30 din ka demand test; sirf muft services aur apna server; issues shuru se, PRs Phase 1 ke baad; risk Medium; doosre mulk baad mein.
- 2026-12-14, owner. Engine: core mein slot, V1 mein `einvoice-validator`, Java sirf testing aur zaroorat par fallback, apna engine baad mein ([ADR-002](../decisions/ADR-002-engine-slot.md)).

- 2026-12-14, owner. Public Large repo. Kaam `development` par, test `staging` par aur live `production` par. Production deploy sirf owner karega.
- 2026-12-14, owner. Documentation ka sara kaam Claude ka, code ka sara kaam Codex ka. Claude docs `development` par push karta hai. CLI command `ispan`.
- 2026-12-14, owner. Poora project abhi design hoga, build phases mein. Phase 1: core library, `ispan` CLI, rules pack. Baad mein: web checker (Astro, Cloudflare Pages) aur API server / hosted version (owner ka server). Database aur mobile layer nahin.
- 2026-12-14, owner. Sab open source; root license Apache-2.0 ([ADR-001](../decisions/ADR-001-public-open-source.md)).
- 2026-12-14, owner. Ek hi public repo, teen branches. Saara kaam aur docs `development` par; docs public hain aur owner ne yeh maana. `production` mein sirf code, `README.md`, `LICENSE` aur zaroori public files; `Docs/` aur workflow files kabhi nahin. Project mukammal hone par docs alag private repo mein le jaane ka faisla tab.
- 2026-12-14, owner. Claude apni alag branch par push karta hai; Codex use `development` mein merge karta hai.

## Kaam Baqi

- Owner "Product Design Approved".
- Gap-finder ke baqi hisse: GF-07 compare ke option naam aur CI policy (Stage 7, `architect`, Codex); GF-08 install channels pakke (Roadmap); GF-09 prototype ki manzoori (owner); GF-10 wazahat wale fatal rules ki ginti (Stage 7; matn Claude, jorna Codex).
- Release se pehle privacy test aur license review (public binary mein kya jaye).
- Poori research reports repo se bahar rahein; sirf tasdeeq shuda nateeje aur sources product design mein.
- Pehli dafa `production` ke liye kaam ya prompt banate waqt "production mein docs nahin" wala qaida us mein likhna aur bheji jaane wali files ki list owner se manzoor karwana.

## Ho Chuka

- 2026-12-14, Claude. Gap-finder GF-01 se GF-10: support table, engine ke paimane, engine test report, ADR-003 (Java ship nahin, `UNSUPPORTED`, exit codes 0–5, data masking, licenses alag), compare qaida, J6–J8 aur R4, demand prototype, wazahat coverage; ADR-001/002 status notes aur AGENTS.md boundaries.
- 2026-12-14, Codex. `0.0.2`–`0.0.4` merge aur tags; product design par `gap-finder quick` (10 kamiyan).

- 2026-12-14, Claude. Product design mein owner ke 10 jawab, engine ka faisla, roles, safar, edge cases, V1/baad mein/nahin aur kamyabi; ADR-002 aur ADR index; AGENTS.md mein risk Medium. Promaris (8,357) aur hupe1980 (338) ke farq Gemini ke haq mein durust kiye.

- 2026-12-14, Claude. Codex aur Gemini ki reports ka muqabla; aham daaway sources khol kar jaanche (Peppol 3.1.0 ki tareekhein aur 6 fatal rules, teen Rust validators, §27 UStG, XRechnung versions, CEN license). Gemini ki Peppol tareekhein ghalat nikleen. `00-product-design.md` mein research hissa, engine ki tajweez, 30 din ka demand test aur owner ke 10 sawal.

- 2026-12-14, Claude. Root `AGENTS.md` (Console template se), Apache-2.0 `LICENSE`, ADR-001 (ek repo, production mein sirf code) aur ADR index, paanch layer folders, khaali `README.md`, `versions.lock.json` aur `design.tokens.json` (`{}`), `.github/workflows/`, `docker/` aur `scripts/` ke `.gitkeep`, aur research brief. Secrets scan chala. Code, CI workflow aur Console ki project file is tabdeeli mein nahin.
- 2026-12-14, Codex. GitHub se local clone, teenon branches ki tracking aur tag check kiye. Docs ka structure Console ke Large project rules se milaya aur secrets scan kiya.
