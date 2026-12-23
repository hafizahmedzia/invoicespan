Document Status: In Use (2026-12-14).

# Repo Overview

| Folder | Kya | Haalat |
| --- | --- | --- |
| `core/` | `invoicespan-core` library | V1 (Phase 1) |
| `cli/` | `invoicespan` crate, binary `ispan` | V1 (Phase 1) |
| `rules-pack/` | `invoicespan-rules`: profiles, wazahatein, BT map | V1 (Phase 1) |
| `vendor/` | Engine ki copy, Peppol 3.1.0 ke patch ke saath ([ADR-008](../decisions/ADR-008-cli-v1.md)) | V1 (Phase 1) |
| `scripts/` | Checks aur tests (`p0_*`, `v1_*`), CI bhi yehi chalata hai | V1 (Phase 1) |
| `web/` | Static site: wazahat pages (Phase 2); browser checker baad mein (Phase 4) | Phase 2 `Approved`; Phase 4 `Deferred` |
| `server/` | Khaali; hosted API Phase 5 tak mo'akhar ([ADR-007](../decisions/ADR-007-phases-ki-nayi-tarteeb.md)) | Phase 5 `Deferred` |
| `Docs/` | Docs (`production` mein nahin) | — |
| `.github/workflows/` | CI, aur `release-build.yml` (binaries, sirf `release:` wale commit ke tag par) | V1 (Phase 1) |

Andar ka dhancha: [01-system-architecture](../architecture/01-system-architecture.md#dhancha).
