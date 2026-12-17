# InvoiceSpan

InvoiceSpan checks electronic invoices locally and explains common failures in English. This is a **Phase 0 prototype** for Peppol BIS Billing **3.0.22, UBL Invoice**. It is not a release or a certification service.

The CLI runs the schema and two rule sets. It explains 22 fatal rules with a title, the reason, a suggested fix and the applicable business terms (BT) or groups (BG). Other findings still appear. Suggestions never modify your XML.

Credit notes, CII, XRechnung, standalone EN 16931 and Peppol 3.1.0 are outside this prototype. A missing or incomplete check cannot pass.

## Install from source

Use Rust 1.100.1 and Cargo. The pinned tag below contains the validator and explanations. Run the examples from a checkout containing [the synthetic invoices](examples/invoices). Cargo installs the executable separately.

```sh
cargo install --git https://github.com/hafizahmedzia/invoicespan --tag 0.0.27 --locked invoicespan
```

Fetch the verified rules once before checking invoices.

```sh
ispan rules fetch peppol
```

This command downloads the pinned OpenPeppol archive and an ISO Schematron skeleton from Maven Central, checks their digests and builds the local rules cache. The downloaded rules are outside the binary and subject to their own terms. Permission for the external pilot is pending. Set `ISPAN_RULES_DIR` to choose a cache directory.

## Check an invoice

The first command prints a text report. The second prints a single JSON object, including the checks performed and a summary. Both samples should pass.

```sh
ispan check examples/invoices/pass-de-to-de.xml --profile peppol
ispan check examples/invoices/pass-cross-border.xml --profile peppol --format json
```

Try a deliberate failure. Expect exit **1** and a BR-CO-16 explanation about the amount due.

```sh
ispan check examples/invoices/fail-BR-CO-16.xml --profile peppol
```

You can also supply a folder (immediate XML files in filename order) or a single `-` for standard input. The limit is 20 MiB per document. Use UTF-8 without a DOCTYPE. The [GitHub Actions example](examples/github-actions.yml) expects a folder named `invoices` and fails the job on any nonzero exit. Use synthetic data in CI. The example folder here includes intentionally failing files.

## Privacy

Checking works offline. InvoiceSpan reads invoices into memory without uploading, saving or rewriting them. By default, reports use numbered inputs and mask names, addresses, contact details, account numbers and tax identifiers. Amounts, dates and some codes can remain visible. Review reports before sharing. Use `--show-values` only in a private local terminal. Both output streams must be terminals and the `CI` environment variable must be absent.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | All invoices passed, possibly with warnings, or the rules command succeeded |
| 1 | Validation failed, including schema errors |
| 2 | Invalid arguments or input, unreadable file, empty folder or denied disclosure |
| 3 | Incomplete validation, engine failure or caught panic |
| 4 | Unsupported document, profile or version |
| 5 | Rules missing, damaged or mismatched, or fetch failed |

For a batch, the highest document exit code wins. A run-level error can stop the command before it reads any documents.

[Apache-2.0](LICENSE) covers InvoiceSpan's own code and explanations.
