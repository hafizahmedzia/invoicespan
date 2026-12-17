Document Status: Locked (ADR; faisla neeche Status line mein; append-only)

# ADR-006: Phase 3 (Hosted API) Hatana

- **Date:** 2026-12-17
- **Status:** Accepted (owner, 2026-12-17). Owner ke alfaaz (chat): "hosted API abhi hum nahin kar rahe", "phase three ko bilkul skip kar do", "isko bilkul khatm kar do"; hosted API "tab chalayenge jab iski koi zaroorat hogi". Web checker: W0 wazahat pages owner ne manzoor kiye (2026-12-17, "Wazahat pages manzoor"; P0-06 ke baad, public deploy alag haan se); W1 browser checker `Candidate`, demand test ke baad ([report](../reports/claude-web-checker-tajweez-2026-12-17.md)). Badla: [ADR-007](ADR-007-phases-ki-nayi-tarteeb.md) (owner, 2026-12-17): hosted API ab "khatam" nahin balke Phase 5 tak mo'akhar (`Deferred`), aur W1 Phase 2 se nikal kar Phase 4 (`Deferred`).

## Context

[Master roadmap](../roadmap/master-roadmap.md) mein Phase 3 "Hosted API" tha: owner ka server, Axum, invoices save nahin, `0.3.0` se. [ADR-001](ADR-001-public-open-source.md) mein API server ki license (tajweez AGPL-3.0) Pending thi, aur kamai ka ek raasta "hosted version (owner ka server)" likha tha. Asal target Phase 1 ka `ispan` CLI hai, aur demand test (6 German teams, 2026-12-15) ke jawab abhi nahin aaye.

## Decision

- **Phase 3 khatam:** Hosted API roadmap se poori tarah hat gayi. Koi unit, version (`0.3.0`) ya gate us ke liye nahin.
- **Wapsi sirf nayi ADR se:** Agar kabhi hosted API ki zaroorat ho (maslan kisi team ki saaf maang), to naya design aur nayi ADR. Purane Phase 3 ke notes us waqt ka hukm nahin.
- **Release ab Phase 3:** Purana Phase 4 (Release) ab Phase 3 hai; us ka kaam wahi.
- **Web checker:** Phase 2 `Candidate` rehta hai. Server nahin, sirf static site (Cloudflare Pages); jaanch, agar bani, to sirf user ke browser mein. Host ki tajweez `invoicespan.ahmedzia.cc` (owner ka khayal, `Candidate`).
- **`server/` folder:** Ab kisi phase ka hissa nahin. Folder mein sirf khaali `AGENTS.md` hai; hatana code ka kaam hai, Codex ki agli unit ya owner ke kehne par.

## Consequences

- ADR-001 ki "API server AGPL-3.0" wali tajweez aur "kamai: hosted version" ab laagu nahin. Kamai ka raasta (support, baad ke extras) Phase 1 ke baad dobara socha jayega.
- Web checker se aane wale log kisi paid hosted service tak nahin jayenge; web ka faida sirf aazmaish (bina install) aur logon tak pohanch hai.
- Root `AGENTS.md` ki layers table aur stack line P0X-14 ke saath saaf ho gayi (later hosted layer ka naam sirf `server/`, `api/` nahin). `Docs/repo-map/handoff.md` aur `status.md` mein hosted API ki purani baatein Codex agli update par saaf kare (yeh ADR un files ko nahin chhoota).
- [Product design](../prd/00-product-design.md) record hai; us ki hosted API wali lines ab is ADR aur [PRD](../prd/01-prd.md) ke taabe.
