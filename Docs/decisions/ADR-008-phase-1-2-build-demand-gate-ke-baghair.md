Document Status: Locked (ADR; faisla neeche Status line mein; append-only)

# ADR-008: Phase 1 Aur Phase 2 Ka Build Demand Gate Ke Baghair

- **Date:** 2026-12-17
- **Status:** Accepted (owner, 2026-12-17). Owner ke alfaaz (chat, 2026-12-17): "Nahin yaar matlab phase one abhi shuru nahin ho sakta Hai, aur phase two ye do hi to hamare paas total kaam Hai, to phase one mein mere khyal se to bhi shuru kar lena chahiye Hamen, phase one bana ke aur phase two Bas bana bano ke rakh dete Hain, jab emails ke Jawab aayenge to tab dekha jaaega, vaisebhi to abhi project ko hum ek shot mein close kar rahe hain Na".
- **Badalta hai:** [ADR-004](ADR-004-p0-prototype.md) aur [master roadmap](../roadmap/master-roadmap.md) ki woh shart jis mein Phase 1 ka build demand test ki kamyabi ke baad tha, aur roadmap ka "Jawab na aaye" raasta (2027-01-09 tak jawab na aaye to Phase 1 ka bara build nahin). [ADR-007](ADR-007-phases-ki-nayi-tarteeb.md) ki phases ki tarteeb qaim.

## Context

Phase 0 mukammal hai (`0.0.25`, P0X hal `0.0.27`–`0.0.28`). Demand test ke jawab (teamon ke emails) aur OpenPeppol license ka jawab abhi nahin aaye. Pichhli shart ke mutabiq Phase 1 un jawabon tak ruka rehta. Owner nahin chahte ke kaam rukay; woh Phase 1 (CLI V1) aur Phase 2 (W0 wazahat pages) ek shot mein bana kar tayyar rakhna chahte hain, aur jawab aane par aage ka faisla karenge.

## Decision

| Cheez | Pehle | Ab |
| --- | --- | --- |
| Phase 1 (CLI V1) ka build | Demand test ki shart ke baad | Abhi, demand gate ke baghair (`Approved`) |
| Phase 2 (W0) ka build | P0-06 ke baad, `Approved` | Wahi, Phase 1 ke saath ek shot mein |
| Bahari pilot, kisi team ko tool bhejna | OpenPeppol license jawab ke baad | Wahi (badla nahin) |
| Release (Phase 3): GitHub Release, crates.io, `staging`/`production` | Phase 3 gates | Wahi (badla nahin) |
| W0 ka public deploy (Cloudflare Pages, subdomain) | Owner ki alag haan | Wahi (badla nahin) |
| Phase 1 ka scope aur docs ka lock | Stage 4–8 | Wahi: Claude docs "Ready for owner lock" tak laata hai; lock owner ki haan se |

- "Bana kar rakhna" ka matlab: code `development` par, har unit ka tag aur CI hara, binaries sirf CI artifacts (publish nahin), W0 sirf local build aur preview.
- Demand test aur license ke jawab aane par owner tay karenge: Release (Phase 3) kab, aur kya scope badalna hai.

## Consequences

- Roadmap mein Phase 1 ka label `Approved` (build) ho jata hai; scope ka lock alag ("Product Baseline v1" aur "Architecture Baseline v1", owner ki haan par).
- Agar demand test kamzor nikle to Phase 1 ka bana hua code `development` par rehta hai, release nahin hota. Yeh khatra owner ne qabool kiya.
- Codex ko Phase 1 aur 2 ki ek combined goal-mode brief milti hai ([codex-p1-p2-2026-12-17](../briefs/codex-p1-p2-2026-12-17.md)).
