Document Status: Draft

# InvoiceSpan

Aakhri update 2026-12-14, Claude: Codex aur Gemini ki research jaanch kar product design ka research hissa `0.0.3` mein likha, branch `claude/project-thread-mwgmve` par. Codex yeh branch `development` mein fast-forward merge kare aur tags `0.0.2`, `0.0.3` lagaye; phir owner 10 sawalon ke jawab dein.

## Abhi Kahan Hain

[InvoiceSpan](https://github.com/hafizahmedzia/invoicespan) public Large project hai. Kaam `development` par hai; versions `0.0.2` aur `0.0.3` abhi `claude/project-thread-mwgmve` branch par, merge aur tags baqi. Kickoff skeleton mukammal: root [AGENTS.md](../../AGENTS.md) bhara hua, Apache-2.0 `LICENSE`, [ADR-001](../decisions/ADR-001-public-open-source.md), aur paanch layers ke folder (`core/`, `cli/`, `rules-pack/`, `web/`, `server/`) khaali `AGENTS.md` ke saath. Baqi skeleton files khaali hain. [Product design](../prd/00-product-design.md) Draft hai: research hissa likha gaya, UX hisse (roles, safar, V1) owner ke jawabon ke baad. Marhala: Stage 3 (research aur product design).

## Agla Qadam

Owner [product design](../prd/00-product-design.md) ke section 13 ke 10 sawalon ke jawab dein. Phir Claude UX hisse (roles, safar, V1, kamyabi) likhega, Codex `gap-finder quick` chalayega, aur owner "Product Design Approved" kahenge. 30 din ka demand test (section 11) owner ki ijazat se.

## Faisle Baqi

- Project ka risk darja.
- Web checker aur API server ka license (tajweez: web open source, server AGPL-3.0).
- Pehla user, V1 ki hadein aur kamai ka tareeqa (product design section 13).
- Engine: maujooda Rust engine (tajweez `einvoice-validator`) ke upar layer ya apna; tajweez layer, Stage 7 se pehle spike.
- OpenPeppol rule files ki license (repo mein LICENSE nahin mili).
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

- `00-product-design.md` ke UX hisse owner ke jawabon ke baad, phir Codex `gap-finder quick`, phir owner "Product Design Approved".
- Promaris validator ka test daawa (255 ya 8,357 documents) naye README se dobara dekhna.
- Poori research reports repo se bahar rahein; sirf tasdeeq shuda nateeje aur sources product design mein.
- Pehli dafa `production` ke liye kaam ya prompt banate waqt "production mein docs nahin" wala qaida us mein likhna aur bheji jaane wali files ki list owner se manzoor karwana.

## Ho Chuka

- 2026-12-14, Claude. Codex aur Gemini ki reports ka muqabla; aham daaway sources khol kar jaanche (Peppol 3.1.0 ki tareekhein aur 6 fatal rules, teen Rust validators, §27 UStG, XRechnung versions, CEN license). Gemini ki Peppol tareekhein ghalat nikleen. `00-product-design.md` mein research hissa, engine ki tajweez, 30 din ka demand test aur owner ke 10 sawal.

- 2026-12-14, Claude. Root `AGENTS.md` (Console template se), Apache-2.0 `LICENSE`, ADR-001 (ek repo, production mein sirf code) aur ADR index, paanch layer folders, khaali `README.md`, `versions.lock.json` aur `design.tokens.json` (`{}`), `.github/workflows/`, `docker/` aur `scripts/` ke `.gitkeep`, aur research brief. Secrets scan chala. Code, CI workflow aur Console ki project file is tabdeeli mein nahin.
- 2026-12-14, Codex. GitHub se local clone, teenon branches ki tracking aur tag check kiye. Docs ka structure Console ke Large project rules se milaya aur secrets scan kiya.
