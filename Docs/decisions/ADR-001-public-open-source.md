Document Status: Locked (ADR; faisla neeche Status line mein; append-only)

# ADR-001: Public Open-Source Repo

- **Date:** 2026-12-14
- **Status:** Accepted (owner, 2026-12-14). Web checker aur API server ka license Pending (research ke baad). "Rules pack Apache-2.0" ko [ADR-003](ADR-003-v1-hadein.md) wazeh karta hai: sirf hamari apni files; bahar ke rules apni license par. Badla: [ADR-006](ADR-006-phase-3-hatana.md) (2026-12-17): API server aur "kamai: hosted version" ab laagu nahin. Phir [ADR-007](ADR-007-phases-ki-nayi-tarteeb.md) (2026-12-17): hosted API Phase 5 (`Deferred`); us ki license tab tay hogi.

## Context

Console GitHub Rules ke mutabiq naye repos private hote hain. Owner ne InvoiceSpan ko shuru se public open-source project banaya: maqsad hai ke developers aur companies e-invoice validator ko bina rukawat apne kaam mein laga sakein, aur project logon tak khud pohanche. Poora project (core library, `ispan` CLI, rules pack, web checker, API server) abhi design hota hai aur build phases mein (owner, 2026-12-14).

## Decision

- **Public Repo:** `hafizahmedzia/invoicespan` public rahega; yeh Console ke private-repo default se farq hai, owner ki manzoori se.
- **Sab Open Source:** Project ke saare hisse open source honge (owner, 2026-12-14).
- **Root License:** Repo root par Apache-2.0 (`LICENSE`). Yeh core library, `ispan` CLI aur rules pack par laagu hai.
- **Web Checker Aur API Server:** License Pending. Tajweez: web checker open source, API server AGPL-3.0, taa-ke koi isi code se band paid service chalaye to us ki tabdeeliyan khuli rahen. Faisla product design ki research ke baad; tay hone par nayi ADR.
- **Ek Hi Repo (owner, 2026-12-14):** Abhi ek hi public repo aur teen branches (`development`, `staging`, `production`). Saara kaam aur docs `development` par; yeh sab ko nazar aate hain, aur owner ne yeh maana hai.
- **Production Mein Sirf Code:** `production` branch mein sirf code, `README.md`, `LICENSE` aur zaroori public files; `Docs/` aur workflow ki files (handoff, briefs, reports, `AGENTS.md` files) kabhi nahin.
- **Docs Ka Aage:** Project mukammal hone ke baad docs ko alag private repo mein le jaane ka faisla tab hoga, nayi ADR mein.
- **Kamai:** Code bechne se nahin; hosted version (owner ka server), support aur baad ke paid extras. Tafseel product design mein research ke baad.

## Consequences

- `Docs/` ki har file (PRD, architecture, reports, briefs) public hai. Is liye secrets, asal invoices, asal logon ya companies ka data, aur owner ki zaati ya karobari tafseel repo mein kabhi nahin.
- Har dependency aur bahar se aaye rules (maslan Peppol, KoSIT ya CEN ke Schematron files) ka license tasdeeq hona chahiye ke woh Apache-2.0 ke saath chal sakta hai; is ki research product design mein.
- Agar API server alag license (maslan AGPL-3.0) le, to `server/` mein apni `LICENSE` file aur root `README.md` mein wazahat chahiye hogi.
- Repo public hai, is liye CI secrets scan (gitleaks) aur branch protection pehle code se pehle lagane ki tajweez hai; faisla Stage 7 par.
