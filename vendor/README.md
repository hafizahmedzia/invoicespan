# Vendored engine crates

`einvoice-validator` and `einvoice-xpath-eval` 0.4.0 from crates.io, plus `peppol-3.1.0.patch`. Nothing else is changed.

- **Why:** Peppol BIS Billing 3.1.0 is mandatory from 2027-02-22. The published engine cannot load it: it has no `format-integer()` and no pins for 3.1.0 ([upstream issue 57](https://github.com/einvoice-validator/einvoice-validator/issues/57)). Decision: ADR-008 V1-A.
- **What the patch adds:** `format-integer()` for pictures made only of zeros, and the 3.1.0 release (address and SHA-256) beside 3.0.22.
- **Left out:** `bundles/` (compiled CEN rules, EUPL-1.2), `tests/`, `examples/`. This directory holds no OpenPeppol, CEN or KoSIT rules.
- **Check:** `python3 scripts/check_vendor.py` downloads both packages, compares their SHA-256 with `versions.lock.json`, applies the patch and compares every file. `--write` rebuilds the directory.
- **Remove:** when an upstream release supports 3.1.0, delete this directory, the `[patch.crates-io]` section in `Cargo.toml` and the script, pin that release, and run the conformance jobs.

Licences are in each crate's `LICENSES/`.
