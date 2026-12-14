Document Status: Draft (P0 ki had tak, 2026-12-14).

# User Flows

Har flow product design ke safar (`J`) se. Commands ka contract: [04-api-contracts](../architecture/04-api-contracts.md).

| UF | Safar | Flow | P0 | Pages |
| --- | --- | --- | --- | --- |
| UF-01 | J4 Pehli dafa | Source se install (P0) → `ispan rules fetch peppol` → download, hash check, cache mein → `ispan rules list` mein `ready` | Haan | PG-05, PG-06 |
| UF-02 | J1 Rejected invoice | `ispan check invoice.xml --profile peppol` → har finding: rule ID, shiddat, BT field, jagah, wazahat aur fix ka ishara → export theek → dobara PASS | Haan | PG-01, PG-06 |
| UF-03 | J3 CI | `ispan check samples/ --profile peppol --format json > report.json` → exit code se build pass/fail → report artifact | Haan | PG-02 |
| UF-04 | J1 Folder | `ispan check invoices/ --profile peppol` → har file ka verdict, `#n` se (naam ki tarteeb; masked mode mein naam nahin, BR-13 `Candidate`) → aakhir mein ginti aur sab se bura code | Haan | PG-01 |
| UF-05 | J1 stdin | `cat invoice.xml \| ispan check - --profile peppol` → wahi report, file ka naam `<stdin>` | Haan | PG-01 |
| UF-06 | J2 Naya version | `--compare` | Nahin (V1) | PG-03 |
| UF-07 | J5, J7 Support | `--support-report` | Nahin (V1) | PG-04 |
| UF-08 | J6 Update, wapsi | `rules update`, `rules use` | Nahin (V1) | PG-05 |
| UF-09 | J8 Naya rules version | Maintainer metadata update → CI official tests → release | Hissa (P0 mein 3.0.22 pin) | — |

## Ghalat Raaste (P0)

- Rules nahin → exit 5, message: `rules for peppol 3.0.22 not found; run: ispan rules fetch peppol`.
- Credit Note ya CII → `UNSUPPORTED`, exit 4.
- `--profile` nahin → exit 2 aur supported profiles ki list.
- Poori fehrist: [04-api-contracts](../architecture/04-api-contracts.md#nateeja-ka-silsila-exit-code-kaise-tay-hota-hai).
