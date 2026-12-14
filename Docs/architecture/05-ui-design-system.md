Document Status: Draft (P0, 2026-12-14; gap-finder P0G-16 ke baad).

# Output Design (CLI)

V1 aur P0 mein UI screen nahin, is liye Console Design Rules ke Gates (rang, font, canvas) aur `design.tokens.json` abhi laagu nahin; web checker ke phase mein Stage 5 ke mutabiq ([ADR-004](../decisions/ADR-004-p0-prototype.md)). Yahan sirf terminal output ke qaiday.

## Text Report (PG-01)

```text
samples/inv-001.xml  FAIL  (2 fatal, 0 warnings)
  FATAL  PEPPOL-EN16931-R001  BT-23  /Invoice
         Business process (BT-23) is missing
         Why: Peppol needs the process ID to route the invoice.
         Fix: Set cbc:ProfileID to the Peppol BIS Billing 3.0 process ID.
  FATAL  schema  line 12:5  cbc:IssueDate
         Schema error (invalid value) in element cbc:IssueDate (no explanation yet)
samples/inv-002.xml  PASS
samples/cn-001.xml   UNSUPPORTED  UBL Credit Note is not supported in this version

3 entries: 1 pass, 1 fail, 1 unsupported. 1 of 2 findings explained.
Profile peppol 3.0.22 · rules sha256 0bec0d84c444 · einvoice-validator 0.4.0 · values masked
Exit code 4
```

## Qaiday

- **Pehle nateeja:** har entry ki pehli line: raasta, verdict, ginti ya wajah. Phir findings: fatal pehle, phir warnings; ek darje ke andar engine ki tarteeb.
- **Finding ki line:** darja, rule ID (na ho to `schema` ya `(no rule id)`), BT sirf bt-map se (na ho to khaali), location ya `line L:C`. Phir wazahat ki teen lines, ya engine ka masked matn aur `(no explanation yet)`. Andaze ka fix kabhi nahin.
- **Aakhri teen lines:** (1) ginti aur kitni findings ki wazahat thi, (2) profile, release archive ke digest ke pehle 12 characters, engine version, "values masked" ya "values shown", (3) `Exit code N`.
- **Zaban:** English, saada.
- **Rang:** sirf terminal par aur `NO_COLOR`/`--no-color` na ho: `FAIL`/`FATAL` laal, `WARN` peela, `PASS` hara, `INCOMPLETE`/`UNSUPPORTED`/`INPUT_ERROR` magenta. Rang ke baghair bhi har cheez lafz se samajh aaye.
- **Chaurai:** lines wrap nahin; indent 2 aur 9 spaces.
- **stdout aur stderr:** report stdout par; run_error par stdout khaali aur stderr par do lines: `error: rules for peppol 3.0.22 not found` aur `hint: run "ispan rules fetch peppol"`. `rules fetch` ki progress stderr par.
- **Masking:** [03](03-security-architecture.md#masking).
