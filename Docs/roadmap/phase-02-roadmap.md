Document Status: Ready for owner lock (Claude, 2026-12-17). Build `Approved` (owner, 2026-12-17: "Wazahat pages manzoor"; [ADR-008](../decisions/ADR-008-phase-1-2-build-demand-gate-ke-baghair.md)); `astro` dependency owner ke sawal S-3 par. [Master roadmap](master-roadmap.md) ke taabe.

# Phase 2 — Wazahat Pages (W0)

**Maqsad:** har wazahat wale rule ID ka ek static page, taa-ke developer error ID search kare aur seedha wazahat aur fix ka ishara paye; saath CLI install ki guide ([architecture](../architecture/01-system-architecture.md#phase-2-wazahat-pages-w0), PG-07 se PG-09 [page inventory](../prd/05-page-inventory.md)).
**Bahar:** invoice upload, browser mein engine (W1, Phase 4), server, API, form, JavaScript, analytics, cookies, OpenPeppol, CEN ya KoSIT ka matn ya file.
**Branch:** `development`. Har unit ka apna commit aur agla khaali tag.
**Code ki shart:** Phase 1 ke P1-04 tak (wazahat files ka v2 format) aur owner ka S-3 jawab. S-3 "nahin" ho to P2-01 se P2-03 ruk jate hain aur Codex report mein likhta hai.
**Deploy:** sirf local build aur `npm run preview`. Cloudflare Pages se jorna, DNS (`invoicespan.ahmedzia.cc`) aur public deploy owner ki alag haan ke baad, is phase mein nahin.

## Units (Codex)

| Unit | Kya | Acceptance | Depend |
| --- | --- | --- | --- |
| P2-01 | `web/` mein Astro site (S-3): `web/.nvmrc` (Node LTS), `web/package.json` sirf `astro`, `package-lock.json` commit; `scripts/w0_export.py` (stdlib `tomllib`) → `web/src/data/rules.json` (generated, `.gitignore` mein); pages `/`, `/install/`, `/rules/<profile>/<version>/`, `/rules/<profile>/<version>/<ID>/`; matn P2-C1 se bilkul wahi; `web/public/_headers`; CI job `web` (`npm ci`, export, `astro build`) | Test W-1, W-2; `web/dist/` mein har supported profile-version ki har wazahat ID ka page; build zero JavaScript files | P1-04, S-3 |
| P2-02 | Jaanch ke scripts (Python stdlib, `scripts/w0_check.py`): har wazahat ID ka page aur ulta; har internal link ka target; koi bahar ki request (`http(s)://` sirf matn ke links mein, `src`/`href` assets mein nahin); `_headers` ki har line; har page par `lang`, ek `h1`, `title`, alt; koi `<script>`, `<form>`, `<iframe>`; OpenPeppol/CEN ke rule text ka koi tukra nahin (pinned Schematron ke `assert` messages se milao, 30+ harf ka koi bhi milan fail); CI `web` job mein | Test W-3, W-4, W-5; har nakami test (jaan boojh kar toota link, `<script>`, copy kiya message) job ko fail kare | P2-01 |
| P2-03 | Phase 2 audit: build dobara, har test, Break-It, `npm run preview` local par chala kar 5 pages ki jaanch, Cloudflare Pages ki settings ka record (build command, output folder, Node version) `web/AGENTS.md` mein, jora nahin | Report `Docs/reports/codex-p2-audit-<date>.md`; findings `P2X-nn`; Blocker 0 ho to Phase 2 mukammal | P2-02, P1-09 |

## Units (Claude)

| Unit | Kya | Acceptance | Depend |
| --- | --- | --- | --- |
| P2-C1 | Pages ka matn (neeche "Pages Ka Matn") | Ho chuka (2026-12-17); Codex isi ko bilkul wahi lagata hai | — |
| P2-C2 | Sharti: P2-03 ke findings ka hal matn ya wazahat files mein | Sirf jab findings hon | P2-03 |

**Ginti:** Codex 3, Claude 1 (ho chuka) aur ek sharti.

## Pages Ka Matn (P2-C1)

Site English mein (CLI aur wazahat jaisi). `{…}` Codex data se bharta hai. Har page ke footer mein "License" wali line.

**Home (`/`)**

- Title: `InvoiceSpan — plain explanations for e-invoice validation errors`
- H1: `Plain explanations for e-invoice validation errors`
- Intro: `Your Peppol or XRechnung invoice was rejected and the error only says "BR-06" or "PEPPOL-EN16931-R008"? Find the rule ID below. Each page says which field is involved, why the rule exists and what usually fixes it.`
- Har profile-version ka ek link: `{Profile name} {version}: {count} rules explained`
- Search ki jagah: `Use your browser's find (Ctrl+F or Cmd+F) on a rule list to jump to an ID.`
- Neeche: `Want to check the whole invoice on your own machine? Install the InvoiceSpan CLI.` (link `/install/`)

**Rule list (`/rules/{profile}/{version}/`)**

- Title aur H1: `{Profile name} {version} rules`
- Matn: `{count} fatal rules with an explanation. A fatal rule stops the invoice from being accepted.` Phir table: ID (link), title, business terms.

**Rule page (`/rules/{profile}/{version}/{ID}/`)**

- Title: `{ID}: {title} — {Profile name} {version}`
- H1: `{ID}`; neeche `{title}`
- Sections: `Why it fails` (`why`), `How to fix it` (`fix`), `Business terms` (BT/BG list, BT map se), `Applies to` (`{Profile name} {version}, {stylesheet}`), `Last reviewed` (`reviewed`).
- Note: `This is a hint written by InvoiceSpan. It is not the official rule text. The official rule and your receiver's validator decide whether an invoice is accepted.`
- Link: `Check your invoice locally with the CLI` (`/install/`).

**Install (`/install/`)**

- Title aur H1: `Install the InvoiceSpan CLI`
- Matn: `InvoiceSpan runs on your own machine. Your invoice is never uploaded; the CLI only goes online when you fetch the official rules.`
- Source se install ka hissa README ke current command se bilkul wahi (Codex README se data ke taur par le, pinned tag ke saath).
- Binaries: `Ready-made binaries come with the first public release.` (Phase 3 tak yahi.)

**What it is / is not (Install page ka hissa)**

- `It is: a local checker for Peppol BIS Billing and XRechnung UBL invoices, with plain-English explanations.`
- `It is not: an official validator, a certification, an e-invoicing service or an access point. Nothing on this site checks or stores your invoice.`

**Footer (har page)**

- `Explanations © InvoiceSpan contributors, Apache-2.0. Rule IDs belong to their standards (OpenPeppol, CEN, KoSIT); their texts are not reproduced here.`
- `No cookies, no tracking.`

## Tests

- **W-1 Build:** `npm ci` aur `astro build` saaf Node LTS par; generated JSON commit nahin; dobara build par wahi files (byte se, timestamps ke siwa).
- **W-2 Data:** export script har profile-version ki wazahat files aur BT map parhta hai; ghalat TOML par fail; JSON mein sirf hamare fields.
- **W-3 Matn ki safai:** koi OpenPeppol/CEN/KoSIT rule message ya Schematron ka tukra nahin (P2-02 ki jaanch).
- **W-4 Pages:** har wazahat ID ka page, har page se list aur home ka link, koi toota internal link nahin, koi JavaScript, form ya bahar ka asset nahin.
- **W-5 Headers aur a11y:** `_headers` mein CSP, `Referrer-Policy`, `nosniff`; har page par `lang="en"`, ek `h1`, ma'ni wala `title`.

## Break-It

| Case | Nateeja |
| --- | --- |
| Wazahat file mein ID jis ka page na bane | `web` job fail |
| Rule ID mein `/` ya ajeeb harf | Page ka raasta safe (encode) ya build fail, kabhi folder se bahar nahin |
| Wazahat ka matn `<script>` ke saath | Escape ho kar text dikhe, koi script nahin |
| `rules.json` purana (wazahat badli, export nahin chala) | CI hamesha export pehle chalata hai; test |
| Do profiles mein ek hi ID (maslan `BR-06`) | Alag raaste, alag pages |
| Kisi page par bahar ki image ya font | P2-02 fail |

## Done (Phase 2)

P2-01 se P2-03 ke acceptance, CI `web` hara, P2-C1 ka matn bilkul wahi, `web/AGENTS.md` mein local build aur Cloudflare Pages settings ka record; koi deploy nahin. Deploy owner ki alag haan se.
