# ADR-002: Engine Slot, V1 Mein einvoice-validator

- **Date:** 2026-12-14
- **Status:** Accepted (owner, 2026-12-14). Fallback wala hissa [ADR-003](ADR-003-v1-hadein.md) ne badla: Java ship nahin, fail profile `UNSUPPORTED`. Test ho gaya: [engine test](../reports/engine-test-2026-12-14.md) (Peppol 3.0.22 par ghalat PASS 0; 3.1.0 bina patch load nahin hota). Upstream [issue #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) owner ke account se post (2026-12-14); jawab ka intezar.

## Context

InvoiceSpan ko official rules (Peppol BIS, XRechnung, EN 16931) chalane wala engine chahiye. Owner ne poocha ke apna engine banayein ya maujooda use karein, kyunke Codex ke paas kafi credits hain.

- Official rules Schematron aur XSLT 2.0 mein hain. Apna engine yaani apna XPath/XSLT processor, jo har case mein Saxon (official reference) jaisa nateeja de.
- Waqt ke andaze: Codex 9–16 mahine (aam developer ki raftar par); Claude 3–6 hafte (owner ki AI wali raftar par, git history se). Dono mein asal kaam likhna nahin, Saxon se milaan hai. `Andaza`.
- Rust mein teen validators maujood hain ([product design](../prd/00-product-design.md) section 4). `einvoice-validator` official files chalata hai aur Peppol 3.0.22 aur XRechnung 3.0.2 par Saxon se mel ka daawa karta hai, lekin us ka ek hi maintainer hai aur Peppol 3.1.0 ka pin nahin. `hupe1980/en16931` rules haath se likhta hai aur us ke 77 mulki rules baqi hain (60 fatal), jo ghalat PASS de sakte hain. `Pakka`.
- Teeno research (Claude, Codex, Gemini) ki raaye: abhi apna engine nahin; mehnat wazahat aur version compare par, jo InvoiceSpan ka asal farq hai.

## Decision

- **Engine Slot:** core mein engine ke liye ek interface. `ispan` ki command, report aur exit codes engine se azad; andar engine badla ja sake.
- **V1 Engine:** `einvoice-validator` (MIT). Ek chhota binary, user ko Java nahin chahiye.
- **Java Sirf Testing:** KoSIT Validator aur phive-rules (Java) CI mein "official jawab" (reference) ke taur par. Yeh user ko ship nahin hote.
- **Fallback:** 2–3 din ke test mein `einvoice-validator` Peppol 3.1.0 par fail ho, to sirf us hisse ke liye Java engine (phive ya KoSIT) fallback. Yeh kaise chalega (user ki machine par Java ki shart ya sirf hosted version mein) Stage 7 (`architect`) mein tay hoga.
- **Apna Engine Baad Mein:** sirf tab jab asal test dikhaye ke maujooda engine rukawat hai. Pehle MIT fork aur upstream mein contribution dekha jaye.
- **Ghalat PASS Nahin:** jis rule ya schema ki jaanch na ho saki, nateeja "jaanch adhoori" hoga, PASS kabhi nahin. Profile hamesha saaf chuna jaye.

## Consequences

- Phase 1 ka zyada waqt wazahat, version compare aur report par lagega, engine par nahin.
- `einvoice-validator` ka ek maintainer hona khatra hai; slot ki wajah se engine badalna mumkin rehta hai, aur MIT ki wajah se fork bhi.
- CI mein Java (KoSIT, phive) chahiye hoga, taa-ke har release se pehle official test suites par milaan ho aur ghalat PASS zero rahe.
- Har report mein engine, profile, rules version aur rules ka hash likha jaye, taa-ke nateeja dobara banaya ja sake.
- Fallback lagne par Java ka bojh aa sakta hai; is ki qeemat test ke nateeje ke baad dekhi jayegi.
- Peppol rules ki redistribution ka license abhi Pending hai; rules download kar ke chalaye jayenge, binary mein nahin.
