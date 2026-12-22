Document Status: Locked (ADR; owner, 2026-12-22)

# ADR-011: Sirf Do Branches

- **Date:** 2026-12-22
- **Status:** Accepted (owner, 2026-12-22, chat: "development aur production sirf do branches chahiye Mujhe"; "default jo branch hai ... vo production wali nazar aae").
- **Badalta hai:** [ADR-001](ADR-001-public-open-source.md) ki "teen branches" wali baat, aur release ka `staging` wala qadam. ADR-001 ka baqi faisla qaim.

## Decision

- **Faisla:** repo mein sirf `development` aur `production`. Saara kaam, code aur docs, seedha `development` par; `production` mein sirf jaanchi hui public files. `staging` aur `claude/*` branches hata di jayengi.
- **Default branch:** GitHub par `production`, taa-ke logon ko public cheez nazar aaye; `development` hamare kaam ki. 2026-12-22 ko badli.
- **Kyun:** ek hi jagah kaam ho to owner, Claude aur Codex sab ek hi cheez dekhte hain. CLI aur static pages ka koi alag staging server hai bhi nahin.
- **Doosre options:** teen branches (release se pehle ek alag rukne ki jagah, magar har release par ek merge zyada); har kaam ki alag branch (kaam alag rehta hai, magar milana parta hai).
- **Badalna ho to:** `development` se `staging` dobara banayi ja sakti hai; us mein apna koi kaam nahin tha.

## Consequences

- Codex ki jaanch ab merge ke baad, `development` par hoti hai. Release us ke Blocker aur Important theek hone ke baad hi.
- `production` se pehle ki jaanch `development` ke ek pakke commit par: GitHub CI, paanch platforms ki binary, aur haath se jaanch ([release ki tayyari](../roadmap/phase-03-release-tayyari.md)). Is tareeqe par owner ki haan `Pending`.
- **Release tak repo khaali dikhega:** `production` mein abhi koi file nahin, aur repo ka pata kholne wala wahi dekhega. README tag wali files se aayega jab pehli release `production` mein jaye.
- **GitHub Actions:** haath se chalne wala (`workflow_dispatch`) aur tareekh wala (`schedule`) workflow sirf default branch ki file se chalta hai. Is liye `release-build` ab version ke tag se bhi chalta hai. `ci` aur `web` par asar nahin: woh `development` ke push par chalte hain.
- **Purani planning branch:** `claude/project-thread-f0byeu` (`22ade32`, 2026-12-17, sirf docs) ka commit history mein mila diya, magar us ka matan nahin liya: ADR-008, ADR-009, ADR-010 aur maujooda roadmaps us ki jagah le chuke hain. Us mein owner ka faisla ke Phase 1 aur 2 demand test ke jawab ke baghair banen 2026-12-17 ka tha; 2026-12-22 ko dobara hua.
