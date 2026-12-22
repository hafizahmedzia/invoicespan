Document Status: Locked ("Architecture Baseline v1 — Locked", owner, 2026-12-22, chat; [ADR-008](../decisions/ADR-008-cli-v1.md)). Badalna sirf owner ki haan se. P0 ka hissa (2026-12-14; gap-finder P0G-16 aur dobara jaanch P0R-01/03 aur P0S-01 ke baad).

# Output Design (CLI)

V1 aur P0 mein UI screen nahin, is liye Console Design Rules ke Gates (rang, font, canvas) aur `design.tokens.json` abhi laagu nahin; web checker ke phase mein Stage 5 ke mutabiq ([ADR-004](../decisions/ADR-004-p0-prototype.md)). Yahan sirf terminal output ke qaiday.

## Text Report (PG-01)

```text
#1  FAIL  (2 fatal, 0 warnings)
  FATAL  PEPPOL-EN16931-R001  BT-23  /Invoice
         Business process (BT-23) is missing
         Why: Peppol needs the process ID to route the invoice.
         Fix: Set cbc:ProfileID to urn:fdc:peppol.eu:2017:poacc:billing:01:1.0, the Peppol BIS Billing 3.0 process ID.
  FATAL  schema  line 12:5  cbc:IssueDate
         Schema error (invalid value) in element cbc:IssueDate (no explanation yet)
#2  PASS
#3  UNSUPPORTED  UBL Credit Note is not supported in this version (NOT_SUPPORTED)

3 entries: 1 pass, 1 fail, 0 incomplete, 1 unsupported, 0 input errors. 1 of 2 findings explained.
Profile peppol 3.0.22 · rules archive sha256 0bec0d84c444 · einvoice-validator 0.4.0 · values and file names masked
Exit code 4
```

## Qaiday

- **Pehle nateeja:** har entry ki pehli line: `#n` (masked mode mein raasta kabhi nahin, [03](03-security-architecture.md#file-ka-naam-p0r-01); `--show-values` par `#n` ke baad raasta; stdin `#n <stdin>`), verdict, phir ginti ya wajah. Ginti `(F fatal, W warnings)` sirf jab findings hon, zero bhi poora likha (`0 warnings`); bina findings (maslan `PASS`) koi ginti nahin. Error par wajah `message (CODE)`. `INCOMPLETE` par wajah: D7 (engine ki adhoori report) mein na chalne wali jaanchon ke naam, maslan `not run: PEPPOL-EN16931-UBL (failed)`; D6 (engine ki seedhi ghalti) mein koi naam nahin, sirf `engine failed (ENGINE_FAILED)`. Phir findings: fatal pehle, phir warnings; ek darje ke andar engine ki tarteeb.
- **Finding ki line:** darja, rule ID (na ho to `schema` ya `(no rule id)`), BT sirf bt-map se (kai hon to map ki tarteeb mein comma se bina space, maslan `BT-112,BT-109,BT-110`; na ho to khaali, [02](02-data-model.md#rules-packbt-mappeppol-3022toml)), location ya `line L:C`. Phir wazahat ki teen lines, ya engine ka masked matn aur `(no explanation yet)`. Andaze ka fix kabhi nahin.
- **Aakhri teen lines:** (1) poori ginti, zero wali gintiyan bhi (`N entries: P pass, F fail, I incomplete, U unsupported, E input errors. X of Y findings explained.`; `core/src/render/text.rs`), (2) profile, `rules archive sha256` aur release archive ke digest ke pehle 12 characters, engine version, "values and file names masked" ya "values shown", (3) `Exit code N`.
- **Jagah:** chhota raasta (`/Invoice/cac:TaxTotal[1]`), engine ka lamba XPath nahin; woh JSON mein hai. Anjaane namespace ka element `*`.
- **Zaban:** English, saada.
- **Rang:** sirf terminal par aur `NO_COLOR`/`--no-color` na ho: `FAIL`/`FATAL` laal, `WARN` peela, `PASS` hara, `INCOMPLETE`/`UNSUPPORTED`/`INPUT_ERROR` magenta. Rang ke baghair bhi har cheez lafz se samajh aaye.
- **Chaurai:** lines wrap nahin; indent 2 aur 9 spaces.
- **stdout aur stderr:** report stdout par; run_error par stdout khaali aur stderr par do lines: `error: rules for peppol 3.0.22 not found` aur `hint: run "ispan rules fetch peppol"`. `rules fetch` ki progress stderr par.
- **Masking:** [03](03-security-architecture.md#masking).

## V1 Ke Izafe

`Approved` ([ADR-008](../decisions/ADR-008-cli-v1.md)). Compare (PG-03):

```text
#1  PASS now (3.0.22)  (0 fatal, 1 warnings)  ·  FAIL from 2027-02-22 (3.1.0)  (2 fatal, 0 warnings)
  NEW  FATAL  PEPPOL-EN16931-R276  BT-23  /Invoice
         …wazahat ki teen lines…
  STRICTER  WARN -> FATAL  DE-R-T02  BT-124  /Invoice/cac:AdditionalDocumentReference[1]
         …wazahat ki teen lines…
1 entries now: 1 pass, 0 fail, … · from 2027-02-22: 0 pass, 1 fail, …
Profile peppol 3.0.22 compared with 3.1.0 · …
Exit code 0 (from 3.0.22; use --fail-on-next to fail on 3.1.0)
```

- Compare mein pehle farq (`NEW`, `STRICTER`, `LOOSER`, `GONE`), phir base version ki baqi findings.
- Support report (PG-04) ka namoona [`support.txt`](../../cli/tests/golden/support.txt): pehle kya hai aur kya nahin, phir program, rules ke hash, dobara chalane ki command, phir har document. Rang nahin. `Repeat` line mein `FILE` likha hota hai, asal naam nahin.
- `INFO` findings aakhir mein, darja `INFO`; ginti `(F fatal, W warnings, I info)`, `I info` sirf jab ho.
- Tanbeeh (`notices`) aakhri teen lines se pehle, `note:` se shuru. Rang sirf darje par, matlab hamesha lafz mein.
- `PROFILE_MISMATCH`: `#1  FAIL  not an XRechnung 3.0 document: check the specification identifier, cbc:CustomizationID (BT-24) (PROFILE_MISMATCH)`.
- XRechnung ke asal messages German mein hain. Hamari wazahat English; jahan wazahat na ho wahan asal German matn aur `(no explanation yet)`.
