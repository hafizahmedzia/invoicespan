Document Status: Draft (2026-12-22; owner chalayenge)

# Codex Ke Liye: W0-01 Ki Jaanch

- **Kis Ke Liye:** Codex
- **Branch:** `claude/w0-wazahat-pages`, `development` `53883a1` se
- **Parho:** [report](../reports/claude-w0-wazahat-pages-2026-12-22.md), [phase-02-roadmap](../roadmap/phase-02-roadmap.md), [ADR-009](../decisions/ADR-009-web-ka-stack.md), `web/AGENTS.md`
- **Nateeja:** `Docs/reports/codex-w0-review-<tareekh>.md`. Pehle sirf findings (Blocker, Important, Minor); code owner ki haan ke baad.

## Chalao

`web/AGENTS.md` ki commands, apni copy mein, container ke andar. Saaf install se shuru karo.

## Khaas Taur Par Dekho

1. **Loader (`web/src/lib/rules.ts`):** kya koi kharab ya adhoori TOML file chupke se guzar sakti hai? Rust ke `rules-pack/src/explanations.rs` se milao: jo wahan reject hai woh yahan bhi ho. Ek farq jaan boojh kar hai: `stylesheet` ka naam yahan band list se nahin milaya jata, taa-ke naye profiles jur saken; theek hai ya nahin?
2. **Matn:** 22 pages ka matn, BT/BG, profile aur version TOML se. OpenPeppol ya CEN ka matn, "official" ya certification ka daawa kahin na ho.
3. **Install page:** commands aur un ke gird ka matn README aur asal CLI ke mutabiq.
4. **CLI ka kaam aane par:** `claude/cli-v1` ki nayi TOML files aur README ke saath `npm run check` chalao. Kya test bina wajah tootega?
5. **Accessibility aur UX:** ek asal screen reader, Safari ya Firefox, aur asal phone (yeh teeno Claude ne nahin kiye).
6. **CI:** `.github/workflows/web.yml` ke `paths`, permissions aur pinned versions.
7. **Gap-finder dobara:** roadmap ka pehla daur banane wale ne khud kiya tha, is liye isay phir se karo.

## Merge Par

- Version, tag, `Docs/decisions/README.md` mein ADR-009, `Docs/prd/05-page-inventory.md` mein web pages, `Docs/repo-map/status.md`.
- Deploy, DNS aur Cloudflare is brief ka hissa nahin; owner ki alag haan chahiye.
