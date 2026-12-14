Document Status: In Use (14 December 2026, P0-00f ki jaanch ka record)

# InvoiceSpan · P0-00f ki dobara jaanch

**Chaaron masle docs mein band hain. Is jaanch mein koi naya takraao ya khula Blocker nahi mila.** P0-00f ki shart poori hai. Coding shuru nahi hui. Owner ki alag `P0 Build Approved` aur saat sawalon ke jawab baqi hain.

## Chaar hal aur un ka saboot

[Codex ki pehli jaanch](codex-p0r-recheck-2026-12-14.md), [Claude ka jawab](claude-p0s-fixes-2026-12-14.md) aur [P0-00f ki brief](../briefs/codex-p0-build-2026-12-14.md#p0-00f-p0s-ki-dobara-jaanch) ko [`0.0.12` se `0.0.13` tak ki tabdeeliyon](https://github.com/hafizahmedzia/invoicespan/compare/0.0.12...0.0.13) se milaya. Neeche line numbers `d2e15ea` ke hain. “Band” yahan docs aur test ki likhi hui shart ke liye hai.

| Masla | Haal | Faisle ki wajah aur jagah |
| --- | --- | --- |
| P0S-01 | Band | [Engine](../architecture/01-system-architecture.md) 101–107, 119–124, [JSON](../architecture/02-data-model.md) 90, 102–108, [commands](../architecture/04-api-contracts.md) 62–64 aur [terminal](../architecture/05-ui-design-system.md) 27 seedhi ghalti aur adhoori report alag dikhate hain. [Roadmap](../roadmap/phase-00-roadmap.md) 32–34 ke Tests 2 aur 4 mein dono ke nateeje alag jaanche jayenge. |
| P0S-02 | Band | [Rules fetch](../architecture/04-api-contracts.md#rules-fetch) 106–112 aur [Test 5](../roadmap/phase-00-roadmap.md) 35–39, 64 ab har file ka download alag dekhte hain. Ghalat local hash par usi file ka download rukta hai. Pehle se tayyar pack alag case hai. |
| P0S-03 | Band | [Roadmap](../roadmap/phase-00-roadmap.md) 23–24, 34, 43 mein P0-02 par R1 aur P0-03 par R4, `masked: false` aur panic ki jaanch hai. Test 7 mein text aur JSON dono par khaali stdout, saada stderr aur exit 3 chahiye. OS ke achanak rokne par muqable ke liye koi tayyar JSON file laazmi nahi. |
| P0S-04 | Band | [Data model](../architecture/02-data-model.md) 11, 31–34, 75, 148–150 aur [Test 4](../roadmap/phase-00-roadmap.md) 34 mein `SHA-256`, `MISSING` aur `INVALID` ki wajah aur poori test entries tay hain. Misaal mein jagah bachane wale ishare asal JSON ka hissa nahi honge. |

## Aakhri Blocker ka milaan

Dono sooraton mein exit 3 ka matlab hai ke jaanch mukammal nahi hui. `error.code` batata hai ke engine se koi report mili thi ya nahi.

| Haalat | File ka nateeja | `error.code` | `checks` | Exit |
| --- | --- | --- | --- | --- |
| D6 mein engine ki andarooni ghalti, report nahi mili | `INCOMPLETE` | `ENGINE_FAILED` | `[]`, kisi jaanch ka naam andaze se nahi likha jayega | 3 |
| D7 mein report mili, jaanch adhoori hai | `INCOMPLETE` | `INCOMPLETE` | Schema aur dono stylesheets ki 3 entries, kam az kam ek `FAILED` ya `NOT_RUN` | 3 |
| D6 mein XML kharab ya gehrai had se zyada | `INPUT_ERROR` | `NOT_XML` ya `TOO_DEEP` | `[]` | 2 |

[Engine 0.4.0](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/validator.rs#L570-L599) mein schema ki ghalti ke saath `Transform` ki nakami report ke andar aa sakti hai. [Stylesheet ki report](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/report.rs#L246-L278) mein `RAN` aur `FAILED` dono ka hash milta hai. `NOT_RUN` aur schema ka `sha256` hamesha `null` hai. Pack ka tay-shuda hash `profile.rules` mein rehta hai.

## Doosri simt se jaanch

- [Engine pehle archive aur phir skeleton leta hai](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L245-L254). [Talash har file ki alag hai](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/fetch/mod.rs#L408-L447). Pehli local file ka hash ghalat ho, ya pehli local file durust aur doosri ghalat ho, to network ki zaroorat nahi. Archive network se mil chuka ho aur local skeleton ghalat nikle to exit 5 hai aur skeleton dobara download nahi hota. Teeno sooratein Test 5 mein hain.
- Dono JSON misaalein parhi ja sakin. `check` ki ginti aur exit 4 dobara nikale. Dono sources ka `algorithm` [engine ke lafz](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/src/rulesets/catalogue.rs#L986-L992) se mila. Archive, skeleton aur dono stylesheets ke chaar hashes [0.4.0 ki pins](https://github.com/einvoice-validator/einvoice-validator/blob/v0.4.0/crates/einvoice-validator/pins/fetch-peppol.pins) se mile.
- Pehle har P0S ka hal badli hui files se dekha. Phir Tests 2, 4, 5 aur 7 se wapas JSON, terminal, engine aur unit ki shartein milayin. Koi nayi P0T finding nahi mili.

**Jaanch ki had** — Sirf P0S-01 se 04 aur un se paida hone wale takraao dekhe. Koi code, build, engine run, live rules download, Cargo, CI ya Peppol test nahi chalaya.

**Agla qadam** — [Saaton sawal](claude-p0s-fixes-2026-12-14.md#owner-ke-sawal) owner ke paas Pending hain. [Roadmap](../roadmap/phase-00-roadmap.md) 8 aur 21–24 ke mutabiq P0-01 ke liye ab owner ki alag build manzoori darkar hai. Is report se kisi sawal ka jawab ya coding ki ijazat darj nahi hoti.
