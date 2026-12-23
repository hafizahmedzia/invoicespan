# Changelog

Versions before 0.3.0 were tags on the way to the first public release.

## 0.3.1 and 0.3.2 (2026-12-23)

Not releases: `ispan` and the website stay at 0.3.0. The test scripts try again when more than one download meets a busy server.

## 0.3.0 (2026-12-23)

The first public release. The checks and the explanations are those of 0.2.7.

- Ready-made programs for Linux (x86-64, ARM64), macOS (Apple silicon, Intel) and Windows (x86-64), each with its licenses and a SHA-256.
- The explanations are public at [invoicespan.ahmedzia.cc](https://invoicespan.ahmedzia.cc). The website sets no cookies, does not track visitors and has a [privacy page](https://invoicespan.ahmedzia.cc/privacy/).

## 0.2.7 (2026-12-22)

- `ispan rules use` always leaves a choice that the next check can read. An unsupported version in that file stops every profile, not only its own, until `rules use` writes the file again.
- The fix for a missing line amount (`BR-24`, `PEPPOL-EN16931-R179`) now counts the price base quantity.
- Website: the worked example for `BR-CO-15` has a wrong total that fails in CII too. All eight examples are now tried against the official rules, in UBL and CII.
- Reports show the names of the official signature elements. Names that are not in the schemas stay `*`.
- For users of the Rust library: since 0.2.4, `update_rules` takes a third argument, a function that is called before each download.

## 0.2.6 (2026-12-22)

- Website: clearer colours in light and dark, yellow with clean black and white.

## 0.2.5 (2026-12-22)

- Website: new design on every page, in light and dark, with new fonts.
- Website: the eight rules about totals and VAT amounts (`BR-CO-10` to `BR-CO-17`) show a worked example, with the wrong and the right XML.

## 0.2.4 (2026-12-22)

Fixes from a complete second review.

- A damaged or unreadable choice of `ispan rules use` stops the check. It no longer falls back to the default version. Two commands at once cannot lose a choice.
- Masked and support reports show `*` for element and attribute names that are not in the UBL or CII schemas, and leave out unknown profile names.
- Only regular files and `-` are read. The word DOCTYPE in a comment is no longer an error.
- 102 explanations for Peppol 3.1.0 now also cover a field that is given twice. Corrected: `BR-O-13`, `BR-O-14` and `BR-53` for CII, `GR-R-006`.
- 28 explanations are marked as advice, because their publisher ships the rule without a test.
- Large downloads say that they started, and an unknown option is answered with the options that exist.
- Website: a search stays out of the address and the server log, rules with several causes say so, and the font licenses are included.
- Release archives are the same, byte for byte, each time they are packed.

## 0.2.0 to 0.2.3 (2026-12-22)

- Static website with one page for each rule.

## 0.1.0 (2026-12-22)

- `ispan` for Peppol BIS Billing 3.0.22 and 3.1.0, XRechnung 3.0.2 and EN 16931, in UBL and CII, with an explanation for every fatal rule, comparison of versions, and a support report.
