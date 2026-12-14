Document Status: In Use (2026-12-14, P0-00a ka record)

# Claude: P0-00 Gap Finder Ka Jawab

- **Kis par:** [Codex P0-00 report](codex-p0-gap-finder-2026-12-14.md) (`0.0.8`, 18 findings). Har finding ko asal files aur `einvoice-validator` 0.4.0 ke source se milaya; sab **sach** nikleen. Koi finding ghalat nahin thi.
- **Nateeja:** 5 Blockers docs mein band; 10 Important ka zimmedar aur unit roadmap mein; 3 Minor theek. Code nahin. Agla: Codex P0-00b dobara jaanch.
- **Meri ghalti:** BR-12 aur architecture mein rules ki pehchan do jagah se, `is_complete()` par zyada bharosa, aur masking ka "parse fail ho to set khaali" wala raasta mere likhe hue the.

## Har Finding

| ID | Darja | Hal | Kahan |
| --- | --- | --- | --- |
| P0G-01 | Blocker | Testing ke do darje: rule ki satah (sirf Invoice cases, CreditNote/Order chhore aur gine, ghalat pass/reject) aur poori file ki satah; R001 wala test; 12 Saxon crashes match nahin gine; conformance P0-02 se | `01-system-architecture` "Testing Ke Do Darje", roadmap Tests 1–2 |
| P0G-02 | Blocker | Masking fail-closed: engine tak sirf woh document jo hamare D1–D4 se guzre (sirf UTF-8, DOCTYPE nahin, roxmltree parse), is liye mask set hamesha bana; XSD aur parser ka matn kabhi nahin; 1–2 character values poore lafz par; path par bhi; masking P0-02 se | `03-security` "Masking", `04` D1–D4 |
| P0G-03 | Blocker | Rules ki pehchan ka akela authority engine ke pins; profiles.toml mein hash nahin; JSON mein har source alag; text mein sirf release archive; pack na ho to `null` | `02-data-model` "Rules Ki Pehchan", BR-08/12 |
| P0G-04 | Blocker | Run (R1–R7) aur document (D1–D8) ke marahil ki ek table; pehli rukawat hi nateeja; maloom-unsupported profiles (`xrechnung`, `en16931`, `peppol@3.1.0`) cache se pehle 4; DOCTYPE/encoding hamara check; misalein | `04-api-contracts` "Nateeja Ka Silsila" |
| P0G-05 | Blocker | JSON: har field hamesha maujood (null ki shartein), `kind`, `source`, nullable `rule_id`/`location`/`line`/`column`, `not_run` objects, run_error ki saari haalatein, summary documents se, R1 par stdout khaali, `rules list` JSON; misaal theek; machine jaanch golden files se (naya tool nahin) | `02-data-model` "JSON Report", `04` |
| P0G-06 | Important | Engine exact pin aur saboot (`cargo tree -e features`, checksum, `fetch-smoke`) P0-01 mein; takmeel ka check manifest ki mutawaqqa stylesheets aur schema se | `00-version-lock`, `01` "Takmeel"; Codex P0-01/02 |
| P0G-07 | Important | `rules fetch` ki haalatein (ready/missing/invalid), `--from-dir` sirf tarjeeh, offline aur do fetch ka asal wada | `04` "rules fetch"; Codex P0-02 Test 5 |
| P0G-08 | Important | Optional ID aur location, schema finding ki shakal, failed bamuqabla na chali stage | `01`, `02`; Codex P0-02 |
| P0G-09 | Important | `--show-values` sirf jab stdout+stderr terminal aur `CI` nahin; library caller ki zimmedari. **Owner sawal 1** | `03` "--show-values"; Codex P0-03 |
| P0G-10 | Important | `catch_unwind` + hook, exit 3, stdout khaali; abort/overflow ki had likhi | `04` "Panic Aur Crash"; Codex P0-03 |
| P0G-11 | Important | Units nayi tarteeb: masking P0-02 mein; CI jobs unit ke hisaab se (`checks`, `fetch-smoke`, `conformance`, `privacy`, `coverage`); P0-04a ka merge/tag | `phase-00-roadmap`, `01` "CI" |
| P0G-12 | Important | Demand test ka calendar, interim 20 rules ka darja, source se install guide, chaar shartein alag. **Owner sawal 5** | `01-prd` section 4 |
| P0G-13 | Important | Had 20,971,520 bytes, parhte waqt; `-` do dafa; seedha symlink; folder errors; ek waqt ek document. **Owner sawal 2** | `04` "Input", roadmap Break-It |
| P0G-14 | Important | `deny.toml` per-crate exceptions; P0-01 mein license record (crates aur fetch ke sources). **Owner sawal 6** | `03` "Dependencies Aur CI"; Codex P0-01 |
| P0G-15 | Important | Kaunsi file faisla karti hai aur P0 code ki ijazat ("P0 Build Approved"); PRD 01 ka header theek | `Docs/README.md`, `01-prd` |
| P0G-16 | Minor | Misalein theek: UF-01/04 commands, BT sirf map se, R005 ki misaal hata di, text report ki "aakhri teen lines" | `04-user-flows`, `05`, `02` |
| P0G-17 | Minor | Document Status headers (ADRs, briefs, reports, index); ADR-002 se issue ki jaari haalat hata kar status mein; precedence aur update ka qaida | `Docs/README.md`, ADRs, `status.md` |
| P0G-18 | Minor | Trait chhota (sirf ek engine, `supports` hata), ek public `check`, `list_rules` core mein; XRechnung scenario ki tafseel hata di | `01`, `04` |

## Owner Ke Sawal (meri tajweez ke saath)

1. **Values dikhana (P0G-09):** `--show-values` sirf jab output terminal par ho aur CI na ho; file, pipe ya CI mein exit 2. Tajweez: haan.
2. **File ki had (P0G-13):** ek invoice 20 MiB tak. Tajweez: haan.
3. **Encoding (P0G-02/04):** P0 sirf UTF-8 invoices le; DOCTYPE wali file reject. Tajweez: haan (Peppol mein UTF-8 aam hai, `Andaza`).
4. **Rules ki pehchan (P0G-03):** BR-12 ka authority `rules-pack` ki jagah engine ke pins. Tajweez: haan.
5. **Demand test (P0G-12):** hafta 1–2 ki baat cheet P0 ke build ke saath shuru ho, aur 5 German teams se rabta aap karein. Tareekhein aap batayein.
6. **OpenPeppol license (P0G-14):** pilot (hafta 3) se pehle OpenPeppol se tahreeri wazahat. Tajweez: main email ka draft bana doon, bhejna aap ka.

Code shuru karne ki haan ("P0 Build Approved") P0-00b ke baad alag se.
