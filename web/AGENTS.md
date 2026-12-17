# AGENTS.md — web (W0 wazahat pages)

Root [AGENTS.md](../AGENTS.md) ke qaiday yahan dobara nahin. Phase 2 ([phase-02-roadmap](../Docs/roadmap/phase-02-roadmap.md)); `astro` dependency owner ke sawal S-3 par.

## Scope Aur Parhai

- Sirf static wazahat pages (W0): home, install, har profile-version ki rule list, har wazahat wali rule ID ka page.
- Parho: [phase-02-roadmap](../Docs/roadmap/phase-02-roadmap.md) (units aur pages ka matn), [01-system-architecture](../Docs/architecture/01-system-architecture.md#phase-2-wazahat-pages-w0), [03-security](../Docs/architecture/03-security-architecture.md#v1-phase-1-aur-w0), [05-page-inventory](../Docs/prd/05-page-inventory.md) (PG-07 se PG-09).

## Stack

Astro static output, Node LTS (`web/.nvmrc`). npm package sirf `astro` (S-3 ki manzoori ke baad); koi aur package D-03 ke baghair nahin. Data `../scripts/w0_export.py` (Python standard library) se `src/data/rules.json` (generated, commit nahin).

## Commands

- `python3 ../scripts/w0_export.py` (pehle)
- `npm ci`, `npm run build` (nateeja `dist/`), `npm run preview` (sirf local)
- Jaanch: `python3 ../scripts/w0_check.py dist`

## Qaiday

- Pages ka matn [phase-02-roadmap "Pages Ka Matn"](../Docs/roadmap/phase-02-roadmap.md#pages-ka-matn-p2-c1) se bilkul wahi; badalna Claude ka kaam.
- Koi JavaScript, form, iframe, cookie, analytics, font CDN ya bahar ka asset nahin. CSP aur headers `public/_headers` mein ([01](../Docs/architecture/01-system-architecture.md#phase-2-wazahat-pages-w0)).
- OpenPeppol, CEN ya KoSIT ka rule text ya file kabhi nahin; sirf hamari `rules-pack/explanations/` aur `bt-map/` (Apache-2.0).
- Invoice upload ya engine nahin (W1 Phase 4, `Deferred`).
- Deploy (Cloudflare Pages, `invoicespan.ahmedzia.cc`) sirf owner ki alag haan se. Settings ka record (P2-03, Codex): build command, output folder, Node version yahan likho; jorna nahin.
