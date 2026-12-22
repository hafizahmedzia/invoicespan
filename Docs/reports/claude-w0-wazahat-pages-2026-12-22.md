Document Status: In Use (2026-12-22)

# W0-01: Wazahat Pages (Claude)

- **Branch:** `claude/w0-wazahat-pages` (`development` `53883a1` se). Tag, push aur deploy nahin hue.
- **Plan:** [phase-02-roadmap](../roadmap/phase-02-roadmap.md). **Stack:** [ADR-009](../decisions/ADR-009-web-ka-stack.md). **Jaanch:** [Codex ki brief](../briefs/codex-w0-review-2026-12-22.md).
- **Do daur:** pehla (`85aa896`) is branch ke 22 rules par; [daur 2](#daur-2-cli-v1-ka-poora-data) CLI V1 ke poore data par. Neeche "Daur 2" se pehle ke number pehle daur ke hain.

## Kya Bana

- 22 rules ke 22 pages, list aur search wala pehla page, CLI install guide, aur 404 page.
- Har rule page par: field (BT/BG), masla, wajah, theek karne ka ishara, profile aur version, rule set, jaanch ki tareekh, usi field ke doosre rules, aur ghalti batane ka GitHub link.
- Matn build ke waqt `rules-pack/explanations/` aur `rules-pack/bt-map/` se aata hai, install ki commands `README.md` se, rang aur font `design.tokens.json` se. `web/` mein in ki copy nahin.
- Kai profiles aur versions: ek rule ID ka ek hi page. Matn ek jaisa ho to versions ki list; alag ho to usi page par alag hissa, naya version pehle.
- SEO: har page ka apna title, description aur canonical; `sitemap.xml`, `robots.txt`; 404 `noindex`.
- `.github/workflows/web.yml`: `development` par push aur PR ke liye wahi container aur wahi checks. Yeh abhi GitHub par chali nahin, kyunke push nahin hua.

## Checks (2026-12-22, container mein, saaf install se)

| Check | Nateeja |
| --- | --- |
| Loader, search aur versions ke tests | 31/31 pass |
| Prettier | pass |
| `astro check` (types, hint par bhi fail) | 0 error, 0 warning, 0 hint |
| Build | pass, 26 HTML files |
| Rule pages ki ginti, TOML se alag gin kar | 22 pages, 22 rule IDs |
| Har title, wajah aur fix TOML jaisa hi | pass |
| Andar ke links aur files | 318 dekhe, 0 toote |
| Bahar ke 4 GitHub links | ek dafa haath se dekhe, sab khule; naya issue sign-in mangta hai |
| Chromium: axe WCAG 2.0 se 2.2 A/AA, light aur dark, 25 pages | 0 masla |
| 320 px, 200% text, aur dono saath | kuch kata nahin |
| Keyboard, search, copy button, JavaScript band, doosre host par request | 30/30 browser tests pass (upar ke axe wale samet) |
| `npm audit` | high 0; moderate 4 (neeche) |
| `scripts/check_versions.py` (Rust container) | pass; naya `web` hissa use nahin torta |
| `actionlint` on `web.yml` | pass |

**Break-It, asal build par (nakal files, container ke andar):** khaali `why`, ghayab BT map, kharab TOML, aur README se hati hui command: chaaron par build ruka aur file ka naam bataya. Baqi kharab shaklein unit tests mein hain. Farzi Peppol 3.1.0 aur XRechnung 3.0.2 files, aur matn mein `<b>` aur `&`, ke saath saare tests dobara pass hue.

**Browser mein khud dekha:** pehla page, rule page, install, 404 aur khaali search; desktop, 320 px, light, dark; Tab aur Enter se search se rule tak. Is se do cheezein theek huin jo tests ne nahin pakri thin: install ki commands kat rahi thin, aur `--profile` do lines mein toot raha tha.

**Jo nahin hua:** Safari, Firefox, asal phone, screen reader aur Lighthouse. Rang-andhi nazar ka simulation bhi nahin; rang ke sath hamesha matn hai.

## Page Ka Wazan

Ek rule page: HTML 1.6 KB, CSS 2.3 KB (gzip), do font files 52 KB. JavaScript sirf teen jagah: search 0.7 KB, copy 0.3 KB, 404 0.3 KB.

## Daur 2: CLI V1 Ka Poora Data

`claude/cli-v1` (`6b920ac`) ka `rules-pack/` aur README is branch ke saath mila kar ek alag test folder mein (`git merge-tree`, koi merge nahin). Us data par purana code build nahin hota tha.

| Cheez | Ginti |
| --- | --- |
| Rule pages | 737, TOML ki 737 alag IDs ke barabar (616 UBL files mein, 121 sirf CII mein) |
| Wazahatein | 2,333: UBL 1,597 (4 files), CII 736 (2 files); har ek page par apne format ke label ke neeche |
| Jin IDs ka UBL aur CII dono mein fix hai | 280 |
| Jin pages par ek se zyada wajah hai | 39 |

**Kya badla:**

- **IDs:** aakhir mein ek chhota harf chalta hai (`BR-DE-23-a`), Rust ke loader ki tarah. Do IDs ka URL ek ho to build rukta hai.
- **CII:** `cii/` ki files bhi parhi jati hain. Sirf fix alag ho to ek wajah ke neeche "In UBL" aur "In CII"; wajah bhi alag ho to alag hissa, aur page ke upar us ka seedha link.
- **Koi file chupke se nahin chhoothti:** anjaana folder, `.toml` ke siwa koi file, ya CII file UBL ke folder mein ho to build file ka naam bata kar rukta hai. Test files ko disk se aur `profiles.toml` ki list se alag gin kar milata hai.
- **Search:** chhote harf wali ID har spelling mein milti hai. `BT-1` ab sirf BT-1 ke rules lata hai; pehle BT-10 aur BT-115 bhi aa jate, aur page par field ka link is se ghalat list kholta.
- **"Rules on the same fields":** sab se qareeb 8 tak (warna ek page par 61 tak hote).
- **`ram:`, `rsm:`, `udt:`, `qdt:`** aur attributes (`listID`, `unitCode` waghera) code ki tarah dikhte hain.
- **Install page:** README ki nayi command `ispan rules update` khud aa jati hai; profiles ke naam bhi data se.
- **"Last reviewed":** UBL aur CII ki tareekh alag ho to purani dikhti hai, taa-ke page zyada daawa na kare.
- Naam "EN 16931" ab "EN 16931 rules", kyunke 1.3.16 CEN ke rules ka version hai, standard ka nahin.

**Checks (container mein):**

| Check | Poora data, 737 rules | Is branch ka data, 22 rules |
| --- | --- | --- |
| Unit tests | 43/43 pass | 43/43 pass |
| Prettier, `astro check`, build | pass | pass |
| Bani hui files ke tests | 7/7 pass | 7/7 pass |
| Andar ke links aur files | 11,266 dekhe, 0 toote | 318 dekhe, 0 toote |
| Browser tests (axe light aur dark, 320 px, 200% text, keyboard, search) | 45/45 pass; 739 pages, 27 second | 7 pass, 3 skip |
| `npm audit` | high 0, moderate 4 | wahi |
| `scripts/check_versions.py` (CLI branch ka, Rust container) | pass | daur 1 mein pass |

`actionlint` pass. Is branch par 3 browser tests skip hote hain, kyunke un ka data `claude/cli-v1` mein hai.

**Break-It (nakal files, poore data par):** CII file UBL ke folder mein, anjaana folder, `.yaml` file, CII ka BT map ghayab, ID mein do chhote harf, README mein rules ki command nahin: chhe ke chhe par build ruka. Fix ke khane ka rang jaan boojh kar pheeka kiya to accessibility test fail hua, yani woh asal mein dekh raha hai.

**Raftaar aur wazan:** pehla page 301 KB, gzip 46 KB. Rule page gzip taqreeban 1.8 KB, sab se bara 6.6 KB bina gzip ke. 6 guna dheeme processor par (saste phone ka andaza, asal phone nahin) talaash ka har harf 13 ms ke andar, "Clear" 50 ms.

**Khud dekha:** pehla page, search, `BR-CO-16`, `BR-CO-09`, `BR-03`, `BR-DE-23-a`, `PEPPOL-EN16931-R043-1` aur install; desktop aur 320 px, light aur dark. `BR-03` par CII wale user ko neeche tak scroll karna parta tha; us se upar ke links bane.

**Wazahat ke matn mein jo nazar aaya (kuch nahin badla, CLI session ke liye):**

1. CII ki dono files mein `BR-O-13` aur `BR-O-14`: title aur fix "allowance or charge" dono ki baat karte hain, magar `why` sirf allowances (13) ya sirf charges (14) ki. Wajah bhi dono ka zikr kare to behtar.
2. Peppol 3.1.0 mein 58 groups ka matn harf ba harf ek hai, maslan `R141` aur `R210` ("Party block of the buyer is missing"). Shayad ek invoice aur doosra credit note ka hai; page se yeh farq pata nahin chalta. Ghalti nahin, baad ki behtari.
3. Machine se dekha: UBL ke matn mein CII ka element ya ulta kahin nahin; title mein likha har BT/BG us rule ke map mein hai. Poore 2,333 matn ek ek kar ke nahin parhe, aur official rules se nahin milaye.

## Wazahat Ka Matn

Pehle daur ki 22 wazahatein parhi, koi saaf ghalti nahin mili aur kuch nahin badla. Official rules se dobara nahin milaya (woh P0-04a aur P0-06 mein hua tha).

## Design

Owner ne canvas par chuna: rang Textmarker, font Atkinson Hyperlegible Next aur Mono, layout board wala. [Canvas](https://claude.ai/artifact/DYi6zm2cmciMDJ2hPWt7fL) private hai. Contrast sab pairs par AA se upar (sab se kam: khane ki lakeer 4.0, zaroorat 3.0).

## Packages

Roadmap ki list, sab owner ki manzoori se. `@types/node` 26.6.12 baad mein alag haan se jura (sirf type check). `package.json` ka `overrides` Playwright ka ek hi version rakhta hai; naya package nahin.

## Khatre Aur Baqi

- `npm audit` ke 4 moderate `css-what` se hain (`svgo` ke zariye Astro mein). Sirf build mein, sirf hamari files par. Astro 7 mein abhi hal nahin; deploy se pehle dobara dekhein.
- Public hone se pehle owner ke faisle (roadmap G-01 se G-04): install page OpenPeppol ke jawab se pehle ho ya nahin, Impressum aur privacy page, asal host, deploy ki branch.
- `web.yml` ka pehla asal imtihan push ke baad hoga.
- CLI session naya profile jore to us ka naam `web/src/lib/rules.ts` ke `PROFILES` mein chahiye; `peppol`, `xrechnung` aur `en16931` pehle se hain.
- Merge par: `Docs/decisions/README.md` mein ADR-009 ki line, aur `Docs/prd/05-page-inventory.md` mein web pages (G-10).

## Disk

**Daur 2:** test folder `~/Documents/Claude/invoicespan-w0-merged/` (8.7 MB), checks wala container (1.26 GB, build cache samet), `actionlint` (122 MB), aur volumes `invoicespan-cache-web-node-modules` (217 MB) aur `invoicespan-cache-web-npm` (65 MB). Sab hata diya, `web/dist`, `.astro` aur `test-results` bhi. Disk shuru aur aakhir mein 72%.

**Daur 1:** Kaam ki copy: `~/Documents/Claude/invoicespan-w0/` (pehle se thi, qaim). Is session ne banaya, sab hata diya:

- OrbStack images: check wala container (1.26 GB, build cache samet), `node:26.15.1-bookworm-slim` (376 MB), `actionlint` (122 MB).
- Volumes `invoicespan-cache-web-node-modules` (217 MB) aur `invoicespan-cache-web-npm` (274 MB), aur tajurbe ka `invoicespan-cache-web-spike`.
- `web/dist`, `web/.astro`, `web/test-results`, aur canvas dekhne wala local server.

Baqi: chhoti scratch files 0.6 MB, Mac ke temp folder mein. Disk shuru mein 72%, aakhir mein 72%. Doosre projects ke images, volumes aur cache nahin chhue.
