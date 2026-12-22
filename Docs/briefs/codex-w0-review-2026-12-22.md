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
4. **CLI V1 ka poora data (daur 2):** neeche "Poore Data Par Chalao". Khaas taur par:
   - **UBL aur CII ka label:** kya koi fix ghalat label ke neeche aa sakta hai? Format folder se aata hai aur `stylesheet` ke aakhir se milaya jata hai; `tests/dist.test.ts` har fix ko us ke label ke saath dekhta hai.
   - **Chupke se chhooti file:** `readRepoFolder` ab neeche ke folder bhi parhta hai aur anjaani file par rukta hai. `tests/dist.test.ts` files ko disk se aur `profiles.toml` ki list se alag gin kar milata hai. Koi raasta bacha?
   - **`RuleId`:** aakhir mein sirf ek chhota harf. Rust ke `rule_id` se milao.
   - **Search:** poora ID, phir poora field, phir hissa, phir lafz. `BT-1` ab `BT-115` nahin lata. Asal report ki lines paste kar ke dekho.
   - **39 pages jin par ek se zyada wazahat hai** (maslan `BR-03`, `BR-CO-09`): kya CII ya Peppol 3.0.22 wala user apna hissa foran dhoond leta hai?
   - **"Rules on the same fields"** ab sab se qareeb 8 tak hai. Kaafi hai?
5. **Accessibility aur UX:** ek asal screen reader, Safari ya Firefox, aur asal phone (yeh teeno Claude ne nahin kiye).
6. **CI:** `.github/workflows/web.yml` ke `paths`, permissions aur pinned versions.
7. **Gap-finder dobara:** roadmap ka pehla daur banane wale ne khud kiya tha, is liye isay phir se karo.

## Poore Data Par Chalao

Branches ko merge kiye baghair, repo se:

```bash
mkdir -p ~/Documents/Codex/invoicespan-w0-merged
git archive "$(git merge-tree --write-tree claude/w0-wazahat-pages claude/cli-v1)" | tar -x -C ~/Documents/Codex/invoicespan-w0-merged
```

Phir us folder ke `web/` mein `web/AGENTS.md` ki commands. Umeed: 737 rule pages, 1,597 UBL aur 736 CII wazahatein, koi test skip nahin. Sirf W0 ki branch par teen browser tests skip hote hain, kyunke un ka data `claude/cli-v1` mein hai.

## Merge Par

- Version, tag, `Docs/decisions/README.md` mein ADR-009, `Docs/prd/05-page-inventory.md` mein web pages, `Docs/repo-map/status.md`.
- Deploy, DNS aur Cloudflare is brief ka hissa nahin; owner ki alag haan chahiye.
