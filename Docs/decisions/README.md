Document Status: In Use (2026-12-14). Kuch ADRs par 2026-12-14 tak pehli line ka Document Status nahin tha; 2026-12-14 ko jora gaya (P0G-17), faisle ka matn nahin badla.

# Decisions (ADR Index)

| ADR | Status | Faisla |
| --- | --- | --- |
| [ADR-001](ADR-001-public-open-source.md) | Accepted | Repo public open source, ek hi repo; `production` mein sirf code, docs nahin; root license Apache-2.0; web checker ka license Pending; API server wala hissa ADR-006 ne hataya |
| [ADR-002](ADR-002-engine-slot.md) | Accepted | Core mein engine slot; V1 mein `einvoice-validator`; KoSIT/phive (Java) sirf testing; fallback ko ADR-003 ne `UNSUPPORTED` se badla; apna engine baad mein |
| [ADR-003](ADR-003-v1-hadein.md) | Accepted | Java ship nahin, fail profile `UNSUPPORTED`; exit codes 0–5; data masking aur koi temp copy nahin; har license alag, binary mein rules Pending |
| [ADR-004](ADR-004-p0-prototype.md) | Accepted (P0); D-01–D-08 `Agreed` (owner, 2026-12-14) | Demand prototype P0 PRD/architecture lock se pehle; workspace (core, cli, rules-pack), engine `fetch` feature, profile lazmi, masking by value, rules cache, test data, Engineering Rules |
| [ADR-005](ADR-005-p0-owner-faisle.md) | Accepted (owner, 2026-12-14) | P0 ke saat owner faisle: `--show-values` sirf terminal, 20 MiB had, sirf UTF-8 aur DOCTYPE mana, rules ki pehchan engine se, demand test build ke saath, OpenPeppol license wazahat pilot se pehle, masked mode mein file ka naam nahin; aur "P0 Build Approved" |
| [ADR-006](ADR-006-phase-3-hatana.md) | Accepted (owner, 2026-12-17) | Phase 3 Hosted API hatayi; Release ab Phase 3; web checker sirf static site; W0 wazahat pages manzoor. Hosted API aur W1 ka hissa ADR-007 ne badla |
| [ADR-007](ADR-007-phases-ki-nayi-tarteeb.md) | Accepted (owner, 2026-12-17) | Phases: 0 P0, 1 CLI V1, 2 sirf W0 wazahat pages, 3 Release, 4 W1 browser checker `Deferred`, 5 hosted API `Deferred` |
| [ADR-008](ADR-008-cli-v1.md) | Accepted (owner, 2026-12-22) | CLI V1: Peppol 3.1.0 ke liye engine ka apna patch, pehle V1 ka daaira, ghalat profile par `FAIL`, default version tareekh se. V1-B (daaira) ADR-010 ne badla |
| [ADR-009](ADR-009-web-ka-stack.md) | Accepted (owner, 2026-12-22) | Wazahat pages ka stack: Astro, TypeScript, saada CSS; React, Tailwind aur shadcn/ui nahin |
| [ADR-010](ADR-010-cli-v1-poora.md) | Accepted (owner, 2026-12-22) | V1 mein support report, EN16931 akela aur CII (paimane poore hon to); public release OpenPeppol ke jawab ka intezar nahin karti |
| [ADR-011](ADR-011-do-branches.md) | Accepted (owner, 2026-12-22) | Sirf `development` aur `production`; `staging` hata di. ADR-001 ki teen branches wali baat badli |
