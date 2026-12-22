Document Status: Locked (ADR; owner, 2026-12-22)

# ADR-008: CLI V1 Ka Daaira Aur Faisle

- **Date:** 2026-12-22
- **Status:** Accepted (owner, 2026-12-22, chat: "Manzoor, lock karo"). Isi haan se "Product Baseline v1 — Locked" aur "Architecture Baseline v1 — Locked".
- **Bunyaad:** [engine test 2](../reports/claude-engine-test-v1-2026-12-22.md), [phase-01 roadmap](../roadmap/phase-01-roadmap.md).

## Context

Owner ne 2026-12-22 ko (chat) tay kiya ke CLI V1 aur wazahat pages abhi, do alag Claude sessions mein banen, demand test ke jawab ka intezar kiye baghair. Is kaam ka code Claude likhta hai; Codex merge se pehle jaanchega. PRD aur architecture ke lock maaf nahin hue. Yeh ADR woh baatein tay karta hai jo code se pehle owner ki thin.

## V1-A: Peppol 3.1.0 Ka Raasta

- **Faisla:** engine ke do crates (`einvoice-xpath-eval`, `einvoice-validator` 0.4.0) ki patch wali copy hamare repo ke `vendor/` mein, taqreeban 80 lines ke izafe ke saath. Upstream ko wahi izafa PR ki shakal mein, magar sirf owner ki alag haan par. Upstream ka release aate hi `vendor/` hata dein.
- **Kyun:** 3.1.0 2027-02-22 se lazmi hai. Published engine mein do cheezein kam hain: `format-integer()` aur 3.1.0 ka pata aur hash. [Issue #57](https://github.com/einvoice-validator/einvoice-validator/issues/57) par 2026-12-14 se jawab nahin. Patch 12,050 files par reference se bilkul mila.
- **Doosre options:**

| Raasta | crates.io | Dekh-bhaal | Khatra |
| --- | --- | --- | --- |
| Upstream ka intezar | Theek | Sifar | Tareekh hamare haath mein nahin; `--compare` ruka rahe |
| Sirf PR | Theek, release ke baad | Kam | Manzoori aur release unke haath mein |
| **Apni patch copy (chuna gaya)** | Patch rehne tak `invoicespan` crates.io par nahin ja sakta. GitHub binaries aur `cargo install --git` theek | Engine ke har naye version par patch dobara lagana aur poora conformance | 3.1.0 ke hash hamare (niche) |
| Rule ki ek line badalna | Theek | Zyada: apna downloader aur nayi dependencies | Official file badalni parti hai |

- **Badalna ho to:** `vendor/` folder aur root `Cargo.toml` ki `[patch.crates-io]` lines hatao, engine ka naya version pin karo, conformance chalao. Hamara apna code nahin badalta.
- **[ADR-005](ADR-005-p0-owner-faisle.md) F-04 par asar:** "rules ka version aur hash sirf engine ke pins se" ab bhi sach hai, magar 3.1.0 ki pin us copy mein hum ne likhi. Us ka saboot: archive ka hash GitHub ke official tag se, aur compile ka nateeja Saxon ke nateejon se. `vendor/` mein CEN ya OpenPeppol ki koi rules file nahin (`bundles/` nikaal kar). CI har dafa dekhe ke `vendor/` = crates.io ka asal package + hamara patch, aur kuch nahin.

## V1-B: Pehle V1 Mein Kya Nahin

PRD ka V1 table support report bhi ginta hai, aur support table mein EN16931 akela aur CII bhi "V1 shart" hain. Roadmap ki lean tajweez mein yeh nahin the. Owner ne tay kiya:

- **Faisla:** pehla V1 = Peppol 3.0.22 aur 3.1.0 (Invoice, Credit Note), XRechnung 3.0.2 UBL (Invoice, Credit Note), `--compare`, poori wazahat, `rules update`/`use`, tayyar binaries. **Baad mein:** support report, EN16931 akela, CII/ZUGFeRD, crates.io, SARIF, German.
- **Kyun:** support report ka maqsad aaj ki masked JSON report taqreeban poora karti hai (rule ID, field, jagah, rules ka hash; naam, IBAN aur file ka naam nahin). EN16931 akela test mein paas hai, magar engine use CEN ki file binary mein rakh kar chalata hai, jo [ADR-003](ADR-003-v1-hadein.md) mana karta hai. CII ka test nahin hua.
- **Doosre options:** support report abhi (ek chhota unit); EN16931 akela KoSIT ki download shuda files se (CEN 1.3.16, ek chhota unit); dono.
- **Badalna ho to:** har cheez alag unit hai, kisi bhi waqt jor sakte hain.

## V1-C: Ghalat Profile Par XRechnung

- **Faisla:** `--profile xrechnung` par aisi invoice jis ke BT-24 (`cbc:CustomizationID`) mein XRechnung 3.0 na likha ho → `FAIL`, exit 1, saaf paigham ke saath.
- **Kyun:** KoSIT ka validator aisi invoice ko radd karta hai, siwaye aam EN16931 ID ke, jise woh XRechnung ke rules chalaye baghair "valid" kehta hai. Product design kehta hai ke sirf CEN check par "XRechnung PASS" kabhi nahin. Yeh KoSIT se jaan boojh kar sakht farq hai.
- **Doosre options:** exit 4 (`UNSUPPORTED`): lagta tool ki kami hai, jab ke ghalti invoice mein hai; exit 3 (`INCOMPLETE`): lagta tool kharab hai.
- **Badalna ho to:** ek jagah ka qaida ([04](../architecture/04-api-contracts.md#v1-naye-marhale)), ek test.

## V1-D: Peppol Ka Default Version

- **Faisla:** `--profile peppol` khud woh version le jo aaj lazmi hai: 2027-02-21 tak 3.0.22, 2027-02-22 (UTC) se 3.1.0. `rules use peppol@3.0.22` ya `--profile peppol@3.0.22` se version khud chuna ja sakta hai; purane lazmi version par report mein tanbeeh.
- **Kyun:** product design ka qaida yahi hai. Warna 22 February ko CI purane rules par "PASS" deta rahe aur invoice Peppol par radd ho.
- **Doosre options:** default hamesha hamare release se badle: tab user ko us din naya `ispan` lena parega.
- **Khatra:** us din jis machine par 3.1.0 fetch na hua ho, exit 5 aur `ispan rules fetch peppol` ka ishara milega. Bachao: `rules update` pehle se dono versions le aata hai.
- **Badalna ho to:** `profiles.toml` ki tareekh.

## Consequences

- JSON report ka `schema_version` `"0"` se `"1"`: naye `INFO` darje, `scenario`, `compare` aur `notices` ki wajah se ([02](../architecture/02-data-model.md#v1-json-schema-1)).
- Wazahat aur BT map ki TOML files ka format wahi (`schema = 1`); nayi files `peppol-3.1.0` aur `xrechnung-3.0.2`. Wazahat pages ka kaam nahin tootta.
- Nayi dependency koi nahin.
- Bahari pilot aur public release OpenPeppol ke license jawab tak ruke hue (ADR-005 F-06). Binaries banengi aur har platform par chal kar jaanchi jayengi, kahin upload nahin hongi.
- **Har chhe mahine ka kaam:** Peppol aur KoSIT ke naye rules ke liye engine ki nayi pins chahiyen, upstream se ya hamare patch se. Agli KoSIT configuration 2027 ke shuru mein mutawaqqa hai (`Andaza`, pichli tareekhon se).
