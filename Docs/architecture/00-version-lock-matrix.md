Document Status: Draft (P0, 2026-12-14). Exact versions ka akela owner root `versions.lock.json` hai; yeh file sirf qaida aur wajah.

# Version Lock Matrix

## Qaida

- Codex P0-01 mein har cheez ka us din ka latest stable version check kar ke `versions.lock.json`, `Cargo.toml` aur `rust-toolchain.toml` mein ek jaisa likhe; `Cargo.lock` commit ho (binary project).
- `Cargo.toml` mein `=` ke saath exact sirf `einvoice-validator` (engine ka nateeja version se badalta hai); baqi caret, `Cargo.lock` se pinned.
- Version badalna: alag commit, `versions.lock.json` samet, aur engine ho to official test suites dobara (engine ke paimane, [product design](../prd/00-product-design.md) section 4).
- Nayi dependency sirf owner ki manzoori se ([ADR-004](../decisions/ADR-004-p0-prototype.md) D-03 ki list ke bahar).

## Matrix (P0)

| Cheez | Version | Kyun | Label |
| --- | --- | --- | --- |
| Rust toolchain | Latest stable, kam az kam 1.99 | `einvoice-validator` 0.4.0 ka `rust-version = "1.99"`, edition 2024; engine test 1.99.1 par | `Candidate` |
| Edition | 2024 | Engine jaisa | `Candidate` |
| `einvoice-validator` | `=0.4.0`, `default-features = false, features = ["fetch"]` | Engine test isi par (D-02) | `Candidate` |
| Peppol BIS Billing | 3.0.22 (engine ke pin: commit `38d693d`, CEN 1.3.16) | 2026-12-14 se lazmi; engine ka pin | `Approved` (scope), version pin engine se |
| `clap` | Latest stable 4.x, `derive` | Arguments | `Candidate` |
| `serde`, `serde_json` | Latest stable 1.x | JSON report | `Candidate` |
| `toml` | Latest stable | Rules pack files | `Candidate` |
| `roxmltree` | Latest stable | Masking ke liye values padhna (sirf memory) | `Candidate` |
| `thiserror` | Latest stable 2.x | Errors | `Candidate` |
| Dev: `assert_cmd`, `predicates`, `tempfile` | Latest stable | CLI tests | `Candidate` |
| CI: `cargo-deny` | Latest stable | License aur advisories | `Candidate` |
| CI: gitleaks | Latest stable | Secrets scan | `Approved` (Console) |
| GitHub Actions | Full commit SHA par pinned | Console Engineering Rules | `Approved` (Console) |
