Document Status: Locked (ADR; faisla neeche Status line mein; append-only)

# ADR-009: Wazahat Pages Ka Stack (Astro, Saada CSS)

- **Date:** 2026-12-22
- **Status:** Accepted (owner, 2026-12-22): stack, rang, font aur layout. Rang, font aur layout usi din badle: [neeche](#tabdeeli-2026-12-22-design-marigold).
- **Mutalliq:** [ADR-007](ADR-007-phases-ki-nayi-tarteeb.md) (Phase 2 sirf wazahat pages), [phase-02-roadmap](../roadmap/phase-02-roadmap.md).

## Context

Console ka default web stack Astro ke saath React, Tailwind CSS aur shadcn/ui hai. W0 ki site chand qism ke static pages hai: matn, ek list aur ek search ka khana. Login, form ya app jaisi koi screen nahin.

## Decision

1. **Astro + TypeScript + saada CSS.** React, Tailwind, shadcn/ui aur ESLint nahin. Type ki jaanch `astro check`, code ki shakal Prettier.
2. **Rang aur font** root `design.tokens.json` se CSS variables bante hain; us ke siwa koi jagah in ki malik nahin. Rang Textmarker, font Atkinson Hyperlegible Next aur Mono, dono site ke apne host se.
3. **Dark mode** visitor ke system ki setting se; alag button nahin.
4. **Ek rule ID, ek page:** `/rules/<rule-id chhote harf>/`; profiles aur versions usi page par.
5. **Build aur checks container mein:** pinned Node image, exact package versions (`versions.lock.json` ka `web` hissa).

## Kyun

- Kam auzaar matlab kam updates, kam security khabrein, aur visitor ke liye halka page. Search ka JavaScript chand lines ka hai; React us se kai guna bara hota.
- Atkinson Hyperlegible Braille Institute ne kamzor nazar ke liye banaya: `0`/`O` aur `1`/`l`/`I` alag dikhte hain, jo rule IDs mein kaam ki baat hai.

## Doosre Options

- **Console ka default (React, Tailwind, shadcn/ui):** Phase 4 ka browser checker (W1) banay to us ke liye behtar ho sakta hai; tab dobara dekhein.
- **ESLint:** `astro check` aur strict TypeScript is size ke code ke liye kaafi hain; code barhe to jor sakte hain.

## Consequences

- W1 ko React chahiye ho to Astro mein baad mein jur jata hai; pages dobara nahin likhne parte.
- Ready-made components nahin; button, input aur list hamari apni CSS mein hain aur un ki accessibility hamare checks ki zimmedari hai.

## Badalna Ho To

CSS se Tailwind par jana: taqreeban ek file (`web/src/styles/site.css`) ka kaam. URL ki shakal public hone ke baad badalni mushkil hai (purane links ke redirects chahiye honge).

## Tabdeeli (2026-12-22): Design Marigold

- **Faisla (owner, 2026-12-22):** chaar namoonon mein se "Marigold". Decision 2 ka "Textmarker" aur "Atkinson Hyperlegible" ab laagu nahin: rang gehra peela, siyahi aur kaghaz; font Bricolage Grotesque aur code ke liye JetBrains Mono (dono OFL-1.1, site ke apne host se). Baqi faisle (saada CSS, tokens ka ek malik, system ka dark mode, URL) wahi.
- **Kyun:** pehla design owner ko bohot saada laga.
- **Qeemat:** Bricolage mein `0`/`O` aur `1`/`l`/`I` ka farq Atkinson jitna saaf nahin. Rule IDs bare size mein hain, search `0` aur `O` jaisi ghalti khud theek nahin karti, aur XML JetBrains Mono mein hai jahan farq saaf hai.
- **Naya:** `BR-CO-10` se `BR-CO-17` par farzi raqam ki misaal (`web/src/lib/examples.ts`). Sahi jawab code khud ginta hai aur test use wazahat ke elements se milata hai. Baqi pages par misaal nahin, taa-ke koi ghalat misaal na bane.
- **Dark:** namoona sirf light tha; dark rang usi se nikale, contrast har page par axe se jaancha jata hai.
- **Badalna ho to:** `design.tokens.json`, `web/src/styles/site.css` aur font ke do packages.

## Tabdeeli (2026-12-22): Marigold Ke Rang

- **Faisla (owner, 2026-12-22):** "Rang 1", peela aur saaf kaala, light aur dark. Font aur layout wahi.
- **Kyun:** pehle peela bohat tez aur kaala bhoora tha; dark mein bhoori zameen par saara matn peela tha. Ab zameen safed ya saaf kaali, matn kaala ya safed, aur dark mein peela sirf button, kinare aur aham jagah par.
- **Doosre options:** peela aur gehra neela; halka peela aur gehra hara.
- **Badalna ho to:** sirf `design.tokens.json` ka `color` hissa.
