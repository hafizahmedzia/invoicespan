Document Status: Draft (P0, 2026-12-14).

# Output Design (CLI)

V1 aur P0 mein UI screen nahin, is liye Console Design Rules ke Gates (rang, font, canvas) aur `design.tokens.json` abhi laagu nahin; web checker ke phase mein Stage 5 ke mutabiq ([ADR-004](../decisions/ADR-004-p0-prototype.md)). Yahan sirf terminal output ke qaiday.

## Qaiday

- **Pehle nateeja:** har document ki pehli line: raasta, verdict, ginti. Phir findings, fatal pehle, phir warnings; ek shiddat ke andar document ki tarteeb.
- **Aakhri do lines:** summary (ginti aur kitni findings ki wazahat thi), phir profile, rules hash ke pehle 12 characters, engine version aur "values masked" ya "values shown". Phir `Exit code N`.
- **Zaban:** English, saada; rule ka asal matn "Rule text:" ke saath; wazahat na ho to "(no explanation yet)". Andaze ka fix kabhi nahin.
- **Rang:** sirf terminal par aur `NO_COLOR`/`--no-color` na ho: `FAIL`/`FATAL` laal, `WARN` peela, `PASS` hara, `INCOMPLETE`/`UNSUPPORTED`/`INPUT_ERROR` magenta. Rang ke baghair bhi har cheez lafz se samajh aaye.
- **Chaurai:** lines wrap nahin karte; terminal khud kare. Indent 2 aur 9 spaces, jaisa [04-api-contracts](04-api-contracts.md) ki misaal.
- **stdout aur stderr:** report stdout par; `rules fetch` ki progress aur run errors stderr par. JSON mode mein stdout par sirf JSON.
- **Errors:** ek line ka masla aur ek line ka agla qadam, maslan `error: rules for peppol 3.0.22 not found` → `hint: run "ispan rules fetch peppol"`.
- **Masking:** values `***`; `--show-values` par summary mein "values shown".
