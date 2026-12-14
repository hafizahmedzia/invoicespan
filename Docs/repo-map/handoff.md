Document Status: Draft

# InvoiceSpan

Aakhri update 2026-12-14, Claude: kickoff ke root rules, layers, ADR-001 aur research brief `0.0.2` mein, branch `claude/project-thread-mwgmve` par. Codex yeh branch `development` mein fast-forward merge kare, phir owner research karwayein.

## Abhi Kahan Hain

[InvoiceSpan](https://github.com/hafizahmedzia/invoicespan) public Large project hai. Kaam `development` par hai; version `0.0.2` abhi `claude/project-thread-mwgmve` branch par, merge baqi. Kickoff skeleton mukammal: root [AGENTS.md](../../AGENTS.md) bhara hua, Apache-2.0 `LICENSE`, [ADR-001](../decisions/ADR-001-public-open-source.md), aur paanch layers ke folder (`core/`, `cli/`, `rules-pack/`, `web/`, `server/`) khaali `AGENTS.md` ke saath. Baqi skeleton files khaali hain. Marhala: Stage 1–2 (idea aur research plan).

## Agla Qadam

Owner [research brief](../briefs/all-research-2026-12-14.md) teeno (Claude naye session mein, Codex, Gemini) ko alag alag dein aur reports Claude ko laayein. Saath hi owner product design ke sawalon ke jawab dein. Phir Claude reports ki daleel aur sources jaanch kar [product design](../prd/00-product-design.md) likhega.

## Faisle Baqi

- Project ka risk darja.
- Web checker aur API server ka license (tajweez: web open source, server AGPL-3.0).
- Pehla user, V1 ki hadein aur kamai ka tareeqa (research ke baad).
- Engineering Rules ki manzoori (Stage 7).
- Console mein `projects/invoicespan.md` banana.

## Tay Ho Chuka

- 2026-12-14, owner. Public Large repo. Kaam `development` par, test `staging` par aur live `production` par. Production deploy sirf owner karega.
- 2026-12-14, owner. Documentation ka sara kaam Claude ka, code ka sara kaam Codex ka. Claude docs `development` par push karta hai. CLI command `ispan`.
- 2026-12-14, owner. Poora project abhi design hoga, build phases mein. Phase 1: core library, `ispan` CLI, rules pack. Baad mein: web checker (Astro, Cloudflare Pages) aur API server / hosted version (owner ka server). Database aur mobile layer nahin.
- 2026-12-14, owner. Sab open source; root license Apache-2.0 ([ADR-001](../decisions/ADR-001-public-open-source.md)).
- 2026-12-14, owner. Ek hi public repo, teen branches. Saara kaam aur docs `development` par; docs public hain aur owner ne yeh maana. `production` mein sirf code, `README.md`, `LICENSE` aur zaroori public files; `Docs/` aur workflow files kabhi nahin. Project mukammal hone par docs alag private repo mein le jaane ka faisla tab.
- 2026-12-14, owner. Claude apni alag branch par push karta hai; Codex use `development` mein merge karta hai.

## Kaam Baqi

- Research ke baad `00-product-design.md`, phir Codex `gap-finder quick`, phir owner "Product Design Approved".
- Poori research reports repo se bahar rahein; sirf tasdeeq shuda nateeje aur sources product design mein.
- Pehli dafa `production` ke liye kaam ya prompt banate waqt "production mein docs nahin" wala qaida us mein likhna aur bheji jaane wali files ki list owner se manzoor karwana.

## Ho Chuka

- 2026-12-14, Claude. Root `AGENTS.md` (Console template se), Apache-2.0 `LICENSE`, ADR-001 (ek repo, production mein sirf code) aur ADR index, paanch layer folders, khaali `README.md`, `versions.lock.json` aur `design.tokens.json` (`{}`), `.github/workflows/`, `docker/` aur `scripts/` ke `.gitkeep`, aur research brief. Secrets scan chala. Code, CI workflow aur Console ki project file is tabdeeli mein nahin.
- 2026-12-14, Codex. GitHub se local clone, teenon branches ki tracking aur tag check kiye. Docs ka structure Console ke Large project rules se milaya aur secrets scan kiya.
