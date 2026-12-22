# InvoiceSpan

InvoiceSpan checks electronic invoices on your own computer and explains in English why one fails. It is a command-line tool, `ispan`. It is not a certification service.

The explanations are also on a website, one page for each rule: [invoicespan.ahmedzia.cc](https://invoicespan.ahmedzia.cc).

| Profile | Versions | Documents |
| --- | --- | --- |
| `peppol` (Peppol BIS Billing) | 3.0.22, and 3.1.0, which is mandatory from 2027-02-22 | UBL invoice and credit note |
| `xrechnung` | 3.0.2 with the KoSIT configuration of 2026-08-31, including the extension and clean vehicle (CVD) documents | UBL invoice and credit note, CII invoice |
| `en16931` (the European standard on its own) | the CEN rules 1.3.16, from the same KoSIT package | UBL invoice and credit note, CII invoice |

`ispan` sees whether a file is UBL or CII and runs the schema and the official rule sets for it. Every fatal rule has an explanation, with the element names of that format: what is wrong, why it matters, how to fix it, and the business terms (BT) or groups (BG) it is about. Schema errors name the element and the line. Warnings keep the original message, which is German for XRechnung. A check that did not finish never passes. Your XML is never changed.

ZUGFeRD and Factur-X PDF files are not supported yet. The XML inside them is CII, so once you have taken it out you can check it, for example with `--profile en16931`.

## Install

### Download

The [release 0.3.0](https://github.com/hafizahmedzia/invoicespan/releases/tag/0.3.0) has one archive for each system. It needs no other software.

| System | Archive |
| --- | --- |
| Linux, x86-64 | `ispan-0.3.0-x86_64-unknown-linux-musl.tar.gz` |
| Linux, ARM64 | `ispan-0.3.0-aarch64-unknown-linux-musl.tar.gz` |
| macOS, Apple silicon | `ispan-0.3.0-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `ispan-0.3.0-x86_64-apple-darwin.tar.gz` |
| Windows, x86-64 | `ispan-0.3.0-x86_64-pc-windows-msvc.zip` |

Next to each archive is a file with its SHA-256. Compare the two before you unpack: `sha256sum ARCHIVE` on Linux, `shasum -a 256 ARCHIVE` on macOS, `Get-FileHash ARCHIVE` in PowerShell. Then put `ispan` in a folder of your `PATH`.

The programs are not signed with a paid Apple or Microsoft certificate. macOS therefore blocks one that a browser downloaded: once the SHA-256 is right, allow it with `xattr -d com.apple.quarantine ispan`. Windows may warn before the first start.

### Build from source

Use Rust 1.100.1 and Cargo. This gets one version of the source and installs it.

```sh
git clone --depth 1 --branch 0.3.0 https://github.com/hafizahmedzia/invoicespan
cd invoicespan
cargo install --path cli --locked
```

### Get the rules

Then download the rules. `ispan` uses the network for nothing else.

```sh
ispan rules update
```

It gets the pinned packages from their publishers (OpenPeppol, KoSIT, and an ISO Schematron skeleton from Maven Central), compares each with a known SHA-256 and prepares them in a local cache. The rules are not part of `ispan` and stay under the terms of their publishers. We asked OpenPeppol how its rules may be used and have no answer yet, so read their terms before you rely on them. Set `ISPAN_RULES_DIR` to choose the cache directory.

## Check an invoice

The examples use [synthetic invoices](examples/invoices) that come with the source, so run them in its folder, or give the path of your own file. The first two pass. The third fails with exit code **1** and explains BR-CO-16, the amount due.

```sh
ispan check examples/invoices/pass-de-to-de.xml --profile peppol
ispan check examples/invoices/pass-cross-border.xml --profile peppol --format json
ispan check examples/invoices/fail-BR-CO-16.xml --profile peppol
```

- **Profile:** always say which rules to use. `ispan` does not guess them from the invoice. A document that does not declare XRechnung 3.0 fails under `--profile xrechnung`, also when it is a correct EN 16931 invoice. The other way round, `--profile en16931` takes any of these invoices, but a pass there says nothing about the extra rules of Peppol or XRechnung.
- **Input:** regular files, folders (the XML files directly inside, in filename order), or one `-` for standard input. The limit is 20 MiB per document. Use UTF-8 without a DOCTYPE.
- **Output:** text for people, or one JSON object with `--format json`. Text is colored on a terminal, except on Windows; `--no-color` or `NO_COLOR` turns that off.

## Prepare for the next Peppol version

`--compare` checks with two versions at once and shows what changes: new failures, rules that become stricter or looser, and rules that are gone.

```sh
ispan check examples/invoices --profile peppol@3.0.22 --compare 3.1.0
```

The exit code is that of the first version. Add `--fail-on-next` to use the worse one of both, for example in a nightly job.

`--profile peppol` takes the version that is mandatory today (UTC), so it moves to 3.1.0 by itself on 2027-02-22. To stay on one version, name it (`--profile peppol@3.0.22`) or record it:

```sh
ispan rules use peppol@3.1.0
ispan rules list
ispan rules use peppol
```

The last command goes back to the version by date.

In CI, see the [GitHub Actions example](examples/github-actions.yml). It expects a folder named `invoices` and fails the job on any nonzero exit code. Use synthetic data there.

## Privacy

Checking works offline. InvoiceSpan reads invoices into memory and does not upload, save or change them. Reports number the inputs instead of naming the files, and mask names, addresses, contact details, account numbers and tax identifiers. Amounts, dates and some codes can remain visible, so look at a report before you share it. `--show-values` turns masking off. It works only when both output streams are terminals and the `CI` variable is not set.

To ask somebody for help, send a support report:

```sh
ispan check examples/invoices/fail-BR-CO-16.xml --profile peppol --support-report
```

It lists the program and rules with their checksums, the command to repeat the check, and for each finding the rule, the field and its place in the document. It leaves out the original messages, everything written in the invoice, and file names. An element or attribute that is not in the UBL or CII schemas is shown as `*`, because somebody may have made its name up. Nothing is sent: you copy the text yourself.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | All invoices passed, possibly with warnings, or the rules command succeeded |
| 1 | Validation failed, including schema errors and a document of another profile |
| 2 | Invalid arguments or input, unreadable file, empty folder or denied disclosure |
| 3 | Incomplete validation, engine failure or caught panic |
| 4 | Unsupported document, profile or version |
| 5 | Rules missing, damaged or mismatched, or a download failed |

For a batch, the highest code wins. An error in the command itself stops the run before any document is read.

## Help and contributing

Report a problem or an unclear explanation as an [issue](https://github.com/hafizahmedzia/invoicespan/issues), without real invoice data. [SECURITY.md](SECURITY.md) says how to report a security problem in private, [CONTRIBUTING.md](CONTRIBUTING.md) how to run the checks, and [CHANGELOG.md](CHANGELOG.md) what changed.

## License

[Apache-2.0](LICENSE) covers InvoiceSpan's own code and explanations. The validation engine is [einvoice-validator](https://github.com/einvoice-validator/einvoice-validator) (MIT), with a small patch for Peppol 3.1.0 that is described in [vendor](vendor/README.md). Its built-in UBL and CII schemas carry notices of OASIS, UN/CEFACT and W3C.
