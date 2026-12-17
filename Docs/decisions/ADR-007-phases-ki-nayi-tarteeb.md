Document Status: Locked (ADR; faisla neeche Status line mein; append-only)

# ADR-007: Phases Ki Nayi Tarteeb (W1 Phase 4, Hosted API Phase 5)

- **Date:** 2026-12-17
- **Status:** Accepted (owner, 2026-12-17). Owner ke alfaaz (chat): "phase two ka jo pahela hissa hai na, vazaahat pages, ye hamari taraf se manjoor hai", browser checker "isko bas documents mein kahin save kar do, lekin isko phase two ka doosre hisse ke taur par na dikhao", "agar ... hamari demand barhti hai na, to fir hum ... isko phase four ke andar banenge aur phase five ke andar ... apna hosted bana lenge", "phase two ke andar bas vazaahat pages banenge aur phase three ke andar bas release ho jaaega".
- **Badalta hai:** [ADR-006](ADR-006-phase-3-hatana.md) ke do hisse: "Hosted API roadmap se poori tarah hat gayi" ab "Phase 5 tak mo'akhar (`Deferred`)" hai, aur W1 browser checker ab Phase 2 ka hissa nahin, Phase 4 hai. ADR-006 ki baqi baatein (Release Phase 3, web sirf static site, `server/` khaali) qaim.

## Context

ADR-006 ne purana Phase 3 (Hosted API) hata kar Release ko Phase 3 banaya, aur web checker ko Phase 2 mein do hisson mein rakha: W0 wazahat pages (`Approved`) aur W1 browser checker (`Candidate`, shart par). Owner chahte hain ke abhi ke kaam mein sirf woh dikhe jo banna hai, aur W1 aur hosted API demand barhne par alag phases mein aayen.

## Decision

| Phase | Kya | Label |
| --- | --- | --- |
| 0 | Demand prototype (P0) | `Approved`, mukammal (`0.0.25`) |
| 1 | CLI V1, asal product | `Candidate` (demand test ki shart) |
| 2 | Sirf W0 wazahat pages (static, invoice nahin) | `Approved` (owner, 2026-12-17); public deploy owner ki alag haan se |
| 3 | Release | `Candidate` |
| 4 | W1 browser checker | `Deferred`: sirf tab jab demand kamyab ho |
| 5 | Hosted API (owner ka server) | `Deferred`: sirf tab jab demand barhe |

- Phase 4 aur 5 ke liye abhi koi unit, version ya gate nahin. Shuru karne se pehle owner ki saaf haan, aur Phase 5 ke liye naya design aur us waqt ki ADR (license, server, privacy).
- W1 ki tahqeeq aur naap ([report](../reports/claude-web-checker-tajweez-2026-12-17.md), [architecture](../architecture/01-system-architecture.md#aage-phase-4-browser-checker-w1-deferred)) record ke taur par mehfooz; Phase 2 mein nahin dikhaye jate.

## Consequences

- Phase 2 ka kaam chhota: W0 ke 2 units. Phase 3 Release Phase 2 ke baad.
- [ADR-001](ADR-001-public-open-source.md) ki API server license ka sawal Phase 5 tak band; tab dobara khulega.
- Codex aur Claude dono isi tarteeb se docs aur briefs likhen. `Docs/repo-map/status.md` aur `handoff.md` Codex apni agli update mein is ke mutabiq kare (yeh ADR un files ko nahin chhoota).
