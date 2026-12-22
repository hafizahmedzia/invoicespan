Document Status: Locked ("Product Baseline v1 — Locked", owner, 2026-12-22, chat; [ADR-008](../decisions/ADR-008-cli-v1.md)). Badalna sirf owner ki haan se.

# User Flows

Har flow product design ke safar (`J`) se. Commands ka contract: [04-api-contracts](../architecture/04-api-contracts.md).

| UF | Safar | Flow | P0 | Pages |
| --- | --- | --- | --- | --- |
| UF-01 | J4 Pehli dafa | Source se install (P0) → `ispan rules fetch peppol` → download, hash check, cache mein → `ispan rules list` mein `ready` | Haan | PG-05, PG-06 |
| UF-02 | J1 Rejected invoice | `ispan check invoice.xml --profile peppol` → har finding: rule ID, shiddat, BT field, jagah, wazahat aur fix ka ishara → export theek → dobara PASS | Haan | PG-01, PG-06 |
| UF-03 | J3 CI | `ispan check samples/ --profile peppol --format json` → JSON stdout par, exit code se build pass/fail. Report ko file mein redirect kar ke artifact rakhna CI chalane wali team ka alag step hai; [misaal](../../examples/github-actions.yml) sirf stdout aur exit deti hai | Haan | PG-02 |
| UF-04 | J1 Folder | `ispan check invoices/ --profile peppol` → har file ka verdict, `#n` se (naam ki tarteeb; masked mode mein naam nahin, BR-13 `Approved`) → aakhir mein ginti aur sab se bura code | Haan | PG-01 |
| UF-05 | J1 stdin | `cat invoice.xml \| ispan check - --profile peppol` → wahi report, file ka naam `<stdin>` | Haan | PG-01 |
| UF-06 | J2 Naya version | `ispan rules update` → `ispan check invoice.xml --profile peppol --compare 3.1.0` → "abhi PASS, 2027-02-22 se FAIL", naye aur sakht hue rules field aur wazahat ke saath → export theek → dono PASS. CI mein `--fail-on-next` | Nahin (V1) | PG-03 |
| UF-07 | J5, J7 Support | `ispan check invoice.xml --profile peppol --support-report` → user report parh kar khud bhejta hai → support report ki `Repeat` line apni test invoice par chalata hai: wahi profile, version aur rules ke hash (ADR-010) | Nahin (V1) | PG-04 |
| UF-08 | J6 Update, wapsi | `ispan rules update` → har supported version `ready` (ek fail ho to baqi chalte rahen) → masla ho to `ispan rules use peppol@3.0.22` → report mein tanbeeh → `ispan rules use peppol` se wapas default par | Nahin (V1) | PG-05 |
| UF-10 | J1 XRechnung | `ispan rules fetch xrechnung` → `ispan check invoice.xml --profile xrechnung` → verdict, kaunsa XRechnung scenario chala, findings; invoice XRechnung ki na ho to `FAIL` aur BT-24 ka ishara | Nahin (V1) | PG-01, PG-02 |
| UF-11 | J1 EN16931 akela | `ispan rules fetch en16931` → `ispan check invoice.xml --profile en16931` → sirf CEN ke rules ka verdict; Peppol ya XRechnung ka nahin (ADR-010) | Nahin (V1) | PG-01, PG-02 |
| UF-09 | J8 Naya rules version | Maintainer metadata update → CI official tests → release | Hissa (P0 mein 3.0.22 pin) | — |

P0-02 mein UF-01 aur UF-03–05 ke saath UF-02 mein masked finding aur rule ID milti hain. BT, wazahat aur fix ki baari P0-04 aur P0-04a mein hai. [Jaanch ka record](../reports/codex-p0-build-2026-12-15.md#p0-02--0018--15-december-2026).

UF-02–05 mein default report masked hai. P0-03 se `--show-values` sirf tab asal values aur raasta dikhata hai jab stdout aur stderr dono terminal hon aur `CI` set na ho. Warna R4 par `SHOW_VALUES_NOT_ALLOWED` aur exit 2 milta hai. [Privacy test](../../scripts/p0_privacy.py)

## Ghalat Raaste (P0)

- Rules nahin → exit 5, message: `rules for peppol 3.0.22 not found; run: ispan rules fetch peppol`.
- Document ki qism chune hue profile ki nahin (maslan CII `--profile peppol` par) → `UNSUPPORTED`, exit 4.
- `--profile` nahin → exit 2 aur supported profiles ki list.
- Poori fehrist: [04-api-contracts](../architecture/04-api-contracts.md#nateeja-ka-silsila-exit-code-kaise-tay-hota-hai).
