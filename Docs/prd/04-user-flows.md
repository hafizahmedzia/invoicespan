Document Status: Ready for owner lock (V1 flows, Claude 2026-12-17; S-1 se mashroot). P0 flows bane hue.

# User Flows

Har flow product design ke safar (`J`) se. Commands ka contract: [04-api-contracts](../architecture/04-api-contracts.md).

| UF | Safar | Flow | P0 | Pages |
| --- | --- | --- | --- | --- |
| UF-01 | J4 Pehli dafa | Source se install (P0) → `ispan rules fetch peppol` → download, hash check, cache mein → `ispan rules list` mein `ready` | Haan | PG-05, PG-06 |
| UF-02 | J1 Rejected invoice | `ispan check invoice.xml --profile peppol` → har finding: rule ID, shiddat, BT field, jagah, wazahat aur fix ka ishara → export theek → dobara PASS | Haan | PG-01, PG-06 |
| UF-03 | J3 CI | `ispan check samples/ --profile peppol --format json` → JSON stdout par, exit code se build pass/fail. Report ko file mein redirect kar ke artifact rakhna CI chalane wali team ka alag step hai; [misaal](../../examples/github-actions.yml) sirf stdout aur exit deti hai | Haan | PG-02 |
| UF-04 | J1 Folder | `ispan check invoices/ --profile peppol` → har file ka verdict, `#n` se (naam ki tarteeb; masked mode mein naam nahin, BR-13 `Approved`) → aakhir mein ginti aur sab se bura code | Haan | PG-01 |
| UF-05 | J1 stdin | `cat invoice.xml \| ispan check - --profile peppol` → wahi report, file ka naam `<stdin>` | Haan | PG-01 |
| UF-06 | J2 Naya version | `ispan check invoices/ --profile peppol@3.0.22 --compare peppol@3.1.0` → har document ke do verdict, naye/khatam fatal, warning se fatal → exit sirf 3.0.22 se (`--fail-on-next` se dono) | Nahin (V1, Phase 1) | PG-03 |
| UF-07 | J5, J7 Support | `--support-report` | Nahin (lean V1 mein bhi nahin, S-1) | PG-04 |
| UF-08 | J6 Update, wapsi | `rules update`, `rules use` | Nahin (lean V1 mein bhi nahin, S-1) | PG-05 |
| UF-10 | J1 XRechnung | `ispan rules fetch xrechnung` (KoSIT se) → `ispan check rechnung.xml --profile xrechnung` → findings `BR-DE-*` samet; CustomizationID XRechnung ka na ho to `NO_SCENARIO` FAIL | Nahin (V1, Phase 1) | PG-01, PG-02 |
| UF-11 | W0 wazahat page | Developer validator ki rule ID search kare → `invoicespan.ahmedzia.cc/rules/<profile>/<version>/<ID>` (deploy owner ki haan ke baad) → field, wajah, fix ka ishara → CLI install guide | Nahin (Phase 2) | PG-07, PG-08 |
| UF-09 | J8 Naya rules version | Maintainer metadata update → CI official tests → release | Hissa (P0 mein 3.0.22 pin) | — |

P0-02 mein UF-01 aur UF-03–05 ke saath UF-02 mein masked finding aur rule ID milti hain. BT, wazahat aur fix ki baari P0-04 aur P0-04a mein hai. [Jaanch ka record](../reports/codex-p0-build-2026-12-15.md#p0-02--0018--15-december-2026).

UF-02–05 mein default report masked hai. P0-03 se `--show-values` sirf tab asal values aur raasta dikhata hai jab stdout aur stderr dono terminal hon aur `CI` set na ho. Warna R4 par `SHOW_VALUES_NOT_ALLOWED` aur exit 2 milta hai. [Privacy test](../../scripts/p0_privacy.py)

## Ghalat Raaste (P0)

- Rules nahin → exit 5, message: `rules for peppol 3.0.22 not found; run: ispan rules fetch peppol`.
- Credit Note ya CII → `UNSUPPORTED`, exit 4.
- `--profile` nahin → exit 2 aur supported profiles ki list.
- Poori fehrist: [04-api-contracts](../architecture/04-api-contracts.md#nateeja-ka-silsila-exit-code-kaise-tay-hota-hai).
