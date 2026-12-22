Document Status: Ready (2026-12-22)

# Codex Ke Liye: Dobara Jaanch

- **Kis ke liye:** Codex, naya session.
- **Branch:** `development`, aakhri commit. Pehli jaanch `0.2.3` (`fed79a3`) par thi; hal `0.2.4` (`c50c7d3`) mein. Us ke baad `0.2.5`: website ka naya design Marigold; `0.2.6`: us ke rang.
- **Parho:** root `AGENTS.md`, `Docs/repo-map/handoff.md`, `CHANGELOG.md`, `Docs/architecture/validation-evidence.md`, apni pehli report `~/Documents/Codex/invoicespan-review/REPORT.md`.
- **Sirf report.** Asal repo mein koi tabdeeli, commit ya push nahin. Copy, cache aur report `~/Documents/Codex/invoicespan-recheck/` mein; tests OrbStack container mein (Console `AGENTS.md`, "Test, Build Aur Disk").

## Kaam

1. **R01 se R31, ek ek:** apna pehla namoona dobara chalao. Har ek par `Band`, `Adhoora` ya `Khula`, saboot ke saath. Handoff ya changelog ke daawe ko saboot mat maano. R05, R22 aur R24 mein GitHub ki settings aur release owner ke faisle hain: un ki sirf tayyari jaancho.
2. **Naye nuqs:** `git diff 0.2.3 HEAD` poora parho. Khaas taur par:
   - `core/src/selection.rs`: taala, kharab file, do `rules use` ek saath, folder jis par likhne ki ijazat na ho.
   - `core/src/names.txt` aur `location.rs`: koi invoice ka naam report mein nikalta hai? Koi asal schema ka naam ghalti se `*` banta hai?
   - Peppol 3.1.0 ki 102 badli wazahatein: kam se kam 30 ko asal rule ki shart se milao.
   - `active = false` wale 28 rules: kya har ek waqai kabhi fail nahin hota?
   - `scripts/v1_fixes.py`, `v1_names.py`, `check_docs.py`: kya bigaare hue code par fail hote hain?
3. **Website, naya design Marigold** ([ADR-009](../decisions/ADR-009-web-ka-stack.md#tabdeeli-2026-12-22-design-marigold)). Owner ka chuna namoona: `~/Documents/Claude/invoicespan-design-2026-12-22/` (`shots/2home.png`, `2rule.png`, `2homephone.png`, `2rulephone.png`; code `src/page.html`, class `.b`).
   - Pages: home, misaal wala rule (`BR-CO-16`), aam rule (`BR-01`), kai wajah wala (`BR-03`), lamba ID (`PEPPOL-EN16931-R010`), `active = false` wala, install, 404. Chromium aur Firefox mein, 320 px, phone aur computer, light aur dark.
   - Rang namoone se jaan boojh kar alag hain (`0.2.6`, "Rang 1"): malik `design.tokens.json`.
   - Namoone se milao: font, bara heading, search ki patti, kaghaz wala dabba, kaala "How to fix it" hissa. Jaan boojh kar farq: UBL aur CII tabs ke bajaye saath saath (bina JavaScript chalne ke liye), aur dark mode.
   - `web/src/lib/examples.ts`: `BR-CO-10` se `BR-CO-17` ki aathon misaalein asal rule ki shart, BT numbers aur UBL aur CII ke elements se milao. Har rule ke liye ek banai hui invoice mein ghalat raqam se rule fail ho, sahi se pass.
   - Keyboard, 200% matn, bina JavaScript, contrast, screen reader ko "wrong" aur "right" sunai dena. Search ka lafz URL, `referer` ya server tak na jaye. Matn rules pack se lafz ba lafz. Rang ya size `design.tokens.json` se bahar CSS mein na ho. Dono fonts ke license `/licenses.txt` mein.
4. **Naya user:** saaf container mein README ke mutabiq install, `rules update`, ek sahi aur ek ghalat invoice, support report.
5. **Release:** `Docs/roadmap/phase-03-release-tayyari.md` ke qadam aur `production` ki file list chal sakte hain? Kuch shaya, tag ya deploy mat karo.

## Report

`~/Documents/Codex/invoicespan-recheck/REPORT.md`, Roman Urdu:

1. Owner ke liye 5 lines: release ho sakti hai ya nahin, aur kyun.
2. R01–R31 ki table: haalat aur saboot.
3. Nayi findings: Blocker, Important, Minor; file aur line, dohrane ka tareeqa, sab se chhota hal. Pasand ka farq finding nahin.
4. Kya chala, kya nahin chala aur kyun.

Findings na milein to saaf likho; ginti poori karne ke liye mat banao.
