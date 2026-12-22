# Contributing

Bug reports and corrections of explanations are welcome as [issues](https://github.com/hafizahmedzia/invoicespan/issues). Please ask in an issue before you write a larger change. Security problems go to [SECURITY.md](SECURITY.md).

**Never use real data.** Issues, tests and examples contain only invented or officially published invoices: no real names, addresses, account numbers or tax IDs.

Work happens on the branch `development`; the default branch `production` holds only released files. Send pull requests to `development`. Contributions are under [Apache-2.0](LICENSE). Do not copy text of the official rules, which belongs to their publishers.

## Checks

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo deny --locked check
python3 scripts/check_versions.py
python3 scripts/check_vendor.py
python3 scripts/check_docs.py
```

The scripts need Python 3.11. The others need downloaded rules and official test files. `.github/workflows/ci.yml` on `development` shows how to run each of them.

| Script | What it checks |
| --- | --- |
| `check_versions.py`, `check_vendor.py`, `check_docs.py` | pinned versions, the engine copy and its patch, links in the documents |
| `p0_contracts.py`, `v1_support.py` | the command line, JSON, exit codes and the support report, for all profiles |
| `p0_privacy.py` | what reaches the terminal, files and the disk |
| `p0_coverage.py`, `v1_fixes.py` | explanations against the official rules; the steps of a fix on a broken invoice |
| `p0_samples.py` | the invoices in `examples/` |
| `v1_xrechnung.py` | every result against the official KoSIT validator (needs Java) |
| `v1_rules.py`, `p0_fetch.py`, `p0_fetch_cause.py`, `p0_interrupt.py`, `p0_network.py`, `p0_download_counts.py` | downloading, choosing and repairing rules |
| `v1_package.py`, `v1_binary.py` | packing a binary, and using the package like a new user |
| `v1_names.py`, `v1_sources.py`, `fetch_retry.py` | helpers: names of the schemas, pinned test files, retries |

The names `p0_` and `v1_` only say when a script was started. All of them check the current version.
