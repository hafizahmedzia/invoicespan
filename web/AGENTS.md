# AGENTS.md — web (wazahat pages, W0)

Root [AGENTS.md](../AGENTS.md) ke qaiday yahan dobara nahin.

## Scope Aur Parhai

- Static site: har wazahat wale rule ID ka ek page, list aur search, CLI install guide. Invoice upload, engine, tracking, server ya database nahin.
- Parho: [phase-02-roadmap](../Docs/roadmap/phase-02-roadmap.md), [ADR-009](../Docs/decisions/ADR-009-web-ka-stack.md), rules pack ka contract [02-data-model](../Docs/architecture/02-data-model.md).

## Stack

- Astro, TypeScript (strict), saada CSS. React, Tailwind, shadcn/ui aur ESLint nahin (ADR-009).
- Versions `versions.lock.json` ke `web` hisse se; `tests/unit.test.ts` `package.json` aur `Dockerfile` ko us se milata hai.

## Matn Aur Design Ka Malik

- Wazahat ka matn sirf `rules-pack/explanations/` aur `rules-pack/bt-map/` se; `web/` mein copy nahin. Matn mein ghalti mile to yahan mat badlo, owner ko batao.
- Install ki commands `README.md` ke `sh` blocks se (`src/lib/readme.ts`).
- Rang, font aur faasle root `design.tokens.json` se; CSS mein hex ya naya size nahin.
- Raqam ki misaalein (`BR-CO-10` se `17`) `src/lib/examples.ts` mein: farzi raqam, sahi jawab code ginta hai. Nayi misaal sirf us rule ki jo hisab ho aur jis ki ek hi wajah ho.
- Public host sirf `astro.config.ts` ke `site` mein. `tests/dist.test.ts` usi se milata hai.
- Security headers `public/_headers` mein; `tests/site.spec.ts` pages ko unhi headers ke saath chalata hai. Site mein cookie, analytics ya bahar ki cheez aaye to `/privacy/` ka matn bhi ghalat ho jata hai.
- Deploy haath se, jaanche hue tag se: [phase-02-roadmap](../Docs/roadmap/phase-02-roadmap.md#deploy-w0-02).
- Naya profile aaye to us ka dikhne wala naam `src/lib/rules.ts` ke `PROFILES` mein; us ke baghair build ruk jata hai.
- XML format folder se: `explanations/` aur `bt-map/` mein seedhi file UBL, `cii/` mein CII. Koi aur folder, `.toml` ke siwa koi file, ya `stylesheet` ke aakhir mein doosra format ho to build ruk jata hai; `src/lib/rules.ts` ke `SYNTAXES` mein pehle jorna hoga.
- Masla, wajah aur fields ek jaise hon to page par ek hi wajah aur har format ka apna fix, "In UBL" aur "In CII" ke label ke saath. Wajah alag ho to usi page par alag hissa, aur upar us ka link.

## Code Ki Jagah

`src/lib/` (files parhna, jorna, search), `src/components/`, `src/layouts/Page.astro` (har page ka dhancha aur SEO), `src/pages/`, `src/styles/site.css`. `tests/unit.test.ts` build se pehle, `tests/dist.test.ts` bani hui files par, `tests/site.spec.ts` asal browser mein.

## Qaiday

- Search ke lafz URL, server ya storage mein nahin jate; sirf poora rule ID ya BT/BG URL mein aa sakta hai.
- Font ke licenses `/licenses.txt` par; naya font aaye to us ka bhi.
- `package.json` ke `overrides` mein `css-select` aur `css-what` security ke liye hain; `svgo` naya aaye to hata do.

- Site kisi doosre host se kuch nahin uthati (font bhi apna). Bahar ki cheez jorne se pehle owner ki haan.
- JavaScript band ho to list, pages aur links phir bhi chalen.
- Pages ki zaban English. "Official" ya certification ka daawa nahin.
- URL `/rules/<rule-id chhote harf>/` public hone ke baad nahin badalta.

## Commands (sirf container mein, `web/` se)

```bash
docker compose build
docker compose run --rm -T web npm ci --ignore-scripts
docker compose run --rm -T web npm run check
docker compose run --rm --service-ports web npm run dev
```

`npm run check` sab kuch chalata hai: shakal, types, tests, `npm audit` (high par fail), build, bani hui files, aur Chromium mein accessibility aur keyboard.
