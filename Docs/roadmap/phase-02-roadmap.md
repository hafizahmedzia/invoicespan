Document Status: In Use (2026-12-22). W0 ka scope `Approved` (owner, 2026-12-17); rang, font, layout, packages, stack, subdomain aur public deploy bhi `Approved` (owner, 2026-12-22). [Master roadmap](master-roadmap.md#phase-2-wazahat-pages-w0) ke taabe.

# Phase 2: Wazahat Pages (W0)

**Maqsad:** developer ko report ya search se rule ID mile (maslan `BR-CO-16`), woh page khole aur foran samajh jaye: masla kya hai, kyun hai, kaunsa XML element theek karna hai.
**User value:** bina install aur bina invoice diye madad; page se CLI tak ka raasta.
**Bahar:** invoice upload, engine, tracking, server, database, login, OpenPeppol ya CEN ka matn, German zaban, browser checker (Phase 4).
**Branch:** `development` (merge 2026-12-22, `0.2.0`); Codex ki jaanch aur dobara jaanch ho chuki (`0.2.7`).
**Kaun:** is dafa code Claude, jaanch Codex (owner, 2026-12-22).

## Dhancha

```text
web/
  AGENTS.md            layer ke qaiday
  package.json, package-lock.json, tsconfig.json, astro.config.ts
  Dockerfile, compose.yaml   install, build aur checks ka container (pinned Node image)
  src/lib/             rules-pack, README aur tokens parhne wala code
  src/layouts/ src/components/ src/styles/
  src/pages/           index, install, rules/[slug], 404, sitemap.xml, robots.txt, favicon
  tests/               loader ke tests, bani hui files, browser mein accessibility
  scripts/check.ts     sab checks ek command se
```

- **Matn ka raasta:** build `rules-pack/explanations/*.toml` aur `rules-pack/bt-map/*.toml` parhta hai (neeche ke folder samet: `cii/` CII hai, baqi UBL) aur `profile` + `version` + format se jorta hai. `web/` mein matn ki copy nahin. Kharab ya adhoori file (anjaana field, khaali matn, jori ghayab, IDs alag, ek hi profile, version aur format do dafa, anjaana folder) par build ruk jata hai aur file ka naam batata hai.
- **Rang aur font:** root `design.tokens.json` se; CSS mein seedha hex nahin.
- **Install ki commands:** build `README.md` ke code blocks se uthata hai. README badle to page khud badle; command na mile to build fail.

## URL

| Page | URL |
| --- | --- |
| Rules ki list aur search | `/` (search ka link: `/?q=BT-115`) |
| Ek rule | `/rules/br-co-16/` |
| CLI install | `/install/` |

Ek rule ID ka hamesha ek hi page. Wahi rule kai profiles ya versions mein ho to page par "Applies to" ki list; sirf fix alag ho (UBL aur CII) to ek wajah ke neeche dono fix, apne label ke saath; wajah bhi alag ho to usi page par alag hissa, upar us ka link. Wajah: link kabhi nahin badalta, aur Google ko ek jaise do page nahin milte. Public hone ke baad yeh shakal badalna mushkil hai.

## Dependencies

Sab exact version par, aur har ek kam az kam 7 din purani release (nayi release mein chhupi kharabi ka khatra kam). 2026-12-22 ko sab ek saath container mein install, type check aur build ho chuke. `package.json` ka `overrides` Playwright ka ek hi version rakhta hai.

| Package | Version | License | Kaam |
| --- | --- | --- | --- |
| Node.js (image `node:26.15.1-bookworm-slim`) | 26.15.1 LTS | MIT | Build ka engine |
| `astro` | 7.5.2 | MIT | Site banata hai |
| `smol-toml` | 1.9.1 | BSD-3-Clause | TOML parhta hai |
| `typescript` | 6.0.3 | Apache-2.0 | Type check; 7.x abhi `@astrojs/check` ke saath nahin chalta |
| `@astrojs/check` | 0.9.12 | MIT | Astro files ka type check |
| `@fontsource-variable/bricolage-grotesque`, `@fontsource-variable/jetbrains-mono` | 5.3.2, 5.3.1 | OFL-1.1 | Font ki files; site ke apne host se jati hain |
| `@types/node` | 26.6.12 | MIT | Type check ko Node ke functions batata hai |
| `prettier`, `prettier-plugin-astro` | 3.10.3, 1.1.2 | MIT | Code ki shakal |
| `@playwright/test` | 1.66.0 | Apache-2.0 | Asal browser mein checks |
| `@axe-core/playwright` | 4.14.1 | MPL-2.0 | Accessibility ki jaanch |

Font ke siwa yeh sab sirf build aur checks ke auzaar hain. Site par hamara HTML, CSS, font ki files aur chhota sa JavaScript (search, copy button) jata hai.

## Checks

Sab container mein, aur nayi `.github/workflows/web.yml` mein: `prettier --check`, `astro check`, loader ke tests (kharab files samet), build, pages ki ginti TOML se, toote links, aur Chromium mein axe (WCAG AA; light, dark, 320 px), keyboard aur search. `web.yml` `rules-pack/`, `README.md` aur `design.tokens.json` ki tabdeeli par bhi chale, taa-ke CLI ka kaam pages ko chupke se na tore.

## Units

| Unit | Kya | Acceptance | Depend |
| --- | --- | --- | --- |
| W0-00 | Gap-finder `phase` aur plan | Neeche "Gap-Finder"; Blocker 0 | — |
| W0-01 | Site aur pages: loader, index aur search, rule page, install, 404, SEO, design tokens, checks, `web.yml` | Har wazahat wale rule ID ka page aur ginti TOML se mile; upar ke sab checks pass; browser mein desktop, 320 px, dark aur keyboard khud dekha; Break-It neeche | Owner: packages, stack, rang, font |
| W0-02 | Deploy: Cloudflare Pages, subdomain, security headers, `robots.txt` aur canonical ka asal host; analytics sirf alag haan par | Owner ki alag haan; HTTPS par sab pages; headers; wapsi ka tareeqa likha | W0-01, Codex ki jaanch, neeche G-01 se G-04 |

### Deploy (W0-02)

- **Faisla:** Cloudflare Pages, project `invoicespan`, **Direct Upload**: jaanche hue tag se container mein bani `web/dist` ka zip dashboard mein haath se.
- **Kyun:** koi push site ko khud nahin badal sakta, aur Cloudflare ko GitHub ki ijazat ya kisi API token ki zaroorat nahin.
- **Doosre options:** Git se jorna (har push par khud deploy, GitHub ki ijazat chahiye); `wrangler` (API token chahiye).
- **Badalna ho to:** Direct Upload wala project baad mein Git se nahin jurta; naya project bana kar domain us par lana hoga.
- **Har dafa:** tag par `npm run check` pass → `dist` ka zip → Pages → "Create deployment" → `Production` → neeche ki live jaanch.
- **Live jaanch:** HTTPS aur `http` se redirect, headers (`web/public/_headers`), home, ek rule page, bade harf wala rule ka pata, `/privacy/`, 404, `robots.txt`, `sitemap.xml`; koi cookie aur koi Cloudflare analytics script nahin (browser ke `User-Agent` ke saath dekhna; `curl` ko woh script nahin dikhti).
- **Analytics band:** `ahmedzia.cc` par Cloudflare Web Analytics khud har subdomain mein script daalti hai. Configuration Rule "InvoiceSpan: no analytics script" isay sirf is host par band karti hai; CSP bhi usay rokti hai.
- **Pehla deploy:** 2026-12-23, `0.3.0`; oopar ki live jaanch pass.
- **Wapsi:** Pages → Deployments → pichli deployment → "Rollback". Pehli deployment kharab ho to project se domain hatana.

### Break-It (W0-01)

| Case | Nateeja |
| --- | --- |
| Explanations file bina bt-map ke, ya ulta | Build fail, file ka naam |
| Khaali `why`, anjaana field, ghalat `BT-0`, TOML ki ghalti | Build fail, file aur rule ID |
| Wahi rule doosre version mein, matn wahi | Ek page, do versions |
| Wahi rule doosre version mein, matn alag | Ek page, do hisse, naya version pehle |
| Wahi rule UBL aur CII mein, sirf fix alag | Ek page, ek wajah, "In UBL" aur "In CII" |
| CII file UBL ke folder mein, anjaana folder, ya `.toml` ke siwa file | Build fail, file ka naam |
| ID ke aakhir mein chhota harf (`BR-DE-23-a`) | Page, search aur bade harf wala URL, teeno sahi |
| Do IDs jin ka URL ek ho | Build fail, dono IDs |
| Matn mein `<script>` ya `&` | Matn ki tarah dikhe, chale nahin |
| Search mein chhote harf, space, `br co 16`, kuch na mile | Sahi rule mile; na mile to saaf paigham aur agla qadam |
| JavaScript band | Poori list aur sab links phir bhi |
| `/rules/BR-CO-16/` (bade harf) ya anjaana ID | 404 page sahi rule ka link ya search de |
| Lambi ID 320 px par, text 200% | Kuch kata nahin |

## Gap-Finder

Mode `phase`, Claude, 2026-12-22. Console ka qaida hai ke banane wala khud jaanch na kare; is liye yeh pehla daur hai aur Codex ki review brief isay dobara dekhegi. Dekha: roadmap, ADR-007, page inventory, `02-data-model`, `rules-pack/`, README, Console ke Design, GitHub aur Engineering Rules, aur `lessons.md` ki 28 entries. Do sweeps; doosre mein koi naya Blocker ya Important nahin mila. **Blocker 0, Important 6, Minor 4.**

| ID | Qism | Gap | Darja | Kahan band hoga |
| --- | --- | --- | --- | --- |
| G-01 | Undecided | OpenPeppol ka jawab nahin aaya, aur install page logon ko rules download karne ka kehti hai | Important | Band: owner ne release aur site dono manzoor kiye (2026-12-22, [ADR-010](../decisions/ADR-010-cli-v1-poora.md)). README saaf likhta hai ke jawab nahin aaya aur rules publisher ki shartein par hain |
| G-02 | Missing | Site German developers ke liye bhi hai. Germany mein aksar websites par Impressum (malik ka naam aur pata) aur privacy page lazmi hota hai; Cloudflare visitor ka IP dekhta hai | Important | Privacy page ban gaya (`/privacy/`), malik ka naam aur `ahmedzia.cc` ke raaste rabta us par. Ghar ka pata nahin likha. Impressum lazmi hai ya nahin: qanooni sawal, `Pending`; site gair-karobari aur bina ishtihar hai |
| G-03 | Undecided | Canonical aur sitemap ko pakka host chahiye | Important | Band: `invoicespan.ahmedzia.cc` (owner, 2026-12-22) |
| G-04 | Undecided | Deploy kis branch se ho | Important | Band: kisi branch se khud nahin; jaanche hue tag ki bani hui site haath se ([Deploy](#deploy-w0-02)) |
| G-05 | Hidden Dependency | CLI session TOML ka format, profile ke naam ya README ki commands badle to pages tootenge | Important | W0-01: build ki sakht jaanch, `web.yml` ka trigger, aur notes folder mein paigham |
| G-06 | Undecided | `npm audit`: 4 moderate (`css-what`, `svgo` ke zariye Astro mein) | Important | Band: `overrides` ke baad 0 (2026-12-22) |
| G-07 | Mismatch | Console ka default React, Tailwind aur shadcn/ui hai; is site ko zaroorat nahin | Minor | Band: W-3 aur [ADR-009](../decisions/ADR-009-web-ka-stack.md) |
| G-08 | Missing | Pages par `BT-115` ka number hai, us ka standard naam nahin. Naam CEN ke standard se aata hai, is liye khud nahin jora | Minor | Codex ki jaanch; chahiye to `rules-pack` mein alag faisla |
| G-09 | Missing | Matn mein ghalti dikhe to user kahan bataye | Minor | W0-01: har page par GitHub issue ka link |
| G-10 | Mismatch | `Docs/prd/05-page-inventory.md` mein web ke pages ki row nahin; file is kaam ki hadd se bahar hai | Minor | Merge par Codex |

## Owner Ke Faisle

| # | Sawal | Tajweez | Haalat |
| --- | --- | --- | --- |
| W-1 | Rang (5 options canvas par) | 4 · Textmarker | `Approved` (owner, 2026-12-22); usi din W-6 ne badla |
| W-2 | Upar ki dependencies | Sab manzoor | `Approved` (owner, 2026-12-22) |
| W-3 | React, Tailwind, shadcn/ui aur ESLint ke baghair, saada CSS | Haan | `Approved` (owner, 2026-12-22), [ADR-009](../decisions/ADR-009-web-ka-stack.md) |
| W-4 | Font aur layout (5 fonts canvas par) | 1 · Atkinson Hyperlegible; layout board wala | `Approved` (owner, 2026-12-22); usi din W-6 ne badla |
| W-5 | Public deploy aur subdomain; analytics | `invoicespan.ahmedzia.cc` par; analytics nahin | `Approved` (owner, 2026-12-22) |
| W-6 | Naya design (4 namoone) | Marigold: rang, font, layout | `Approved` (owner, 2026-12-22), [ADR-009](../decisions/ADR-009-web-ka-stack.md#tabdeeli-2026-12-22-design-marigold) |
| W-7 | Marigold ke rang (3 combinations asal pages par) | Peela aur gehra neela; owner ne Rang 1 (peela aur saaf kaala) chuna | `Approved` (owner, 2026-12-22), [ADR-009](../decisions/ADR-009-web-ka-stack.md#tabdeeli-2026-12-22-marigold-ke-rang) |

## Done (W0-01)

Upar ki acceptance; Console Definition of Done; doosri nazar ki jaanch. Public deploy is ka hissa nahin.
