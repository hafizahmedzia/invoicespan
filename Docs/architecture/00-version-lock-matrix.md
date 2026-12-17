Document Status: Ready for owner lock (V1 rows neeche, Claude 2026-12-17; S-2 aur S-3 se mashroot). P0 hissa: Draft (2026-12-14; gap-finder P0G-06/15 ke baad). Exact versions ka akela owner root `versions.lock.json` hai; yeh file sirf qaida aur wajah.

# Version Lock Matrix

## Qaida

- **Engine exact:** `einvoice-validator = "=0.4.0"` (crates.io package, VCS commit `64e0440`, registry SHA-256 `36c8aa69…`; Codex P0-00). "Latest stable" wala qaida is par laagu nahin.
- **Baqi:** Codex P0-01 mein har cheez ka us din ka latest stable version le kar `versions.lock.json`, `Cargo.toml` (caret) aur `rust-toolchain.toml` mein ek jaisa likhe; `Cargo.lock` commit (binary project) asal pin hai.
- **Saboot (P0G-06):** P0-01 ki report mein `cargo tree -e features -p invoicespan` ka nateeja (enabled features samet), `einvoice-validator` ka registry checksum `Cargo.lock` se, aur `fetch-smoke` job ka nateeja. Claude ka engine test (`main`, 2026-12-05) published 0.4.0 par khud laagu nahin; published package ka saboot P0-02 ka `conformance` job deta hai.
- Version badalna: alag commit, `versions.lock.json` samet, aur engine ho to `conformance` dobara.
- Nayi dependency sirf owner ki manzoori se (D-03 ki list ke bahar).

## Matrix (P0)

| Cheez | Version | Kyun | Label |
| --- | --- | --- | --- |
| Rust toolchain | Latest stable, kam az kam 1.99 | `einvoice-validator` 0.4.0 ka `rust-version = "1.99"`, edition 2024; engine test 1.99.1 par | `Agreed` (D-02, D-03) |
| Edition | 2024 | Engine jaisa | `Agreed` (D-02, D-03) |
| `einvoice-validator` | `=0.4.0`, `default-features = false, features = ["fetch"]` | Published package; `conformance` job isi par (D-02) | `Agreed` (D-02, D-03) |
| Peppol BIS Billing | 3.0.22 (engine ke pin: commit `38d693d`, CEN 1.3.16) | 2026-12-14 se lazmi; engine ka pin | `Approved` (scope), version pin engine se |
| `clap` | Latest stable 4.x, `derive` | Arguments | `Agreed` (D-02, D-03) |
| `serde`, `serde_json` | Latest stable 1.x | JSON report | `Agreed` (D-02, D-03) |
| `toml` | Latest stable | Rules pack files | `Agreed` (D-02, D-03) |
| `roxmltree` | Latest stable | Masking ke liye values padhna (sirf memory) | `Agreed` (D-02, D-03) |
| `thiserror` | Latest stable 2.x | Errors | `Agreed` (D-02, D-03) |
| Dev: `assert_cmd`, `predicates`, `tempfile` | Latest stable | CLI tests | `Agreed` (D-02, D-03) |
| CI: `cargo-deny` | Latest stable | License aur advisories | `Candidate` |
| CI: gitleaks | Latest stable | Secrets scan | `Approved` (Console) |
| GitHub Actions | Full commit SHA par pinned | Console Engineering Rules | `Approved` (Console) |

## Matrix (V1, Phase 1 aur 2)

| Cheez | Version | Kyun | Label |
| --- | --- | --- | --- |
| `einvoice-validator` | `=0.4.0` jab tak S-2 ka faisla; badalna alag commit aur owner ki haan | 3.1.0 ka raasta | `Agreed` (D-02); badlao S-2 |
| Peppol BIS Billing 3.1.0 | Tag `3.1.0`, commit `35f81df` (OpenPeppol), CEN 1.3.17; lazmi 2027-02-22 | V1 compare aur naya lazmi version | `Approved` (scope); engine S-2 |
| XRechnung | 3.0.2, KoSIT configuration 2026-08-31, Schematron 2.6.0 (engine ke pins); 3.0.x kam az kam 2027-07-31 tak | German pehle users | `Proposed (S-1)` |
| KoSIT validator (sirf CI reference) | Latest stable, pinned URL aur SHA-256 (P1-03 mein Codex) | XRechnung ka reference | `Candidate` (ADR-002/003 ke tehat CI mein Java) |
| Node | Latest LTS (P2-01 mein Codex), `web/.nvmrc` | Astro build | `Proposed (S-3)` |
| `astro` (npm) | Latest stable, `web/package-lock.json` commit | W0 static site | `Proposed (S-3)`; koi aur npm package nahin |
| Nayi Rust crate | Koi nahin | Compare, profiles, date ka hisaab haath se | — |
