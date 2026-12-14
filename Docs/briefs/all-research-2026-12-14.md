Document Status: Locked (record; research ka kaam mukammal, 2026-12-14)

# Brief: InvoiceSpan Product Research

- **Kis Ke Liye:** Claude, Codex aur Gemini; har ek alag session mein, doosron ki report dekhe baghair.
- **Date:** 2026-12-14
- **Stage:** Large Project Rules Stage 2–3 (research aur product design). Nateeje Claude `Docs/prd/00-product-design.md` mein milayega.

## Project

InvoiceSpan ek open-source toolkit hai jo e-invoices check karta hai aur validation errors saaf zaban mein samjhata hai. Repo: `hafizahmedzia/invoicespan` (public).

Ab tak tay (owner, 2026-12-14):

- Poora project abhi design hoga; build phases mein.
- Phase 1: Rust core library, `ispan` CLI, aur rules pack (Peppol BIS 3.0, XRechnung, EN16931).
- Baad ke phases: web checker (Astro, Cloudflare Pages) aur API server / hosted version (owner ka apna server).
- Sab open source. Core, CLI aur rules pack Apache-2.0; web checker aur API server ka license research ke baad.

## Sawal

1. **Log:** Yeh tool kaun use karega (developers, ERP aur accounting software banane wale, Peppol access points, accountants, chhote karobar)? Har group ka masla kya hai aur aaj woh invoice kaise check karte hain?
2. **Mandates:** EU, Germany, Belgium aur doosre aham mulkon mein e-invoicing kab se lazmi hai ya hoga (B2G, B2B; receive aur send alag)? ViDA ka asar.
3. **Maujooda Tools:** KoSIT validator, phive / Peppol validators, Mustang, online validators aur koi Rust tool. Har ek: kya acha karta hai, license, kaun chalata hai, kaise chalta hai, aur GitHub issues, forums ya reviews mein kya shikayatein hain (khaas kar samajh na aane wale error messages).
4. **Rules:** EN16931, Peppol BIS 3.0 aur XRechnung ke Schematron aur doosre artifacts kahan se aate hain, kitni dafa naye versions aate hain, un ka license kya hai, aur kya inhein Apache-2.0 project mein shamil kiya ja sakta hai.
5. **Rust Mein Chalana:** XSLT 2.0 / Schematron ko Rust mein chalane ke kya options hain (Rust libraries, rules ko native Rust mein badalna, bahar ka engine)? Har option ka faida, nuqsan aur risk.
6. **Formats:** UBL aur CII (ZUGFeRD / Factur-X) mein se pehle kya zaroori hai, aur kaunse doosre formats ya mulkon ke rules baad mein maange jayenge?
7. **Poora Project:** Web checker aur hosted API ke liye log kya maangte hain: privacy (invoice store na ho), speed, batch check, CI integration, reports. Ek free web checker kitne logon tak pohanch sakta hai?
8. **License Aur Kamai:** Isi tarah ke open-source projects (developer tools, validators, Plausible, Supabase jaise) ne license aur kamai kaise rakhi (Apache-2.0, AGPL-3.0, open core, hosted version, support), kya kaam kiya aur kya nahin?
9. **Distribution:** cargo / crates.io, Homebrew, Docker, GitHub Action aur CI mein istemal; developers ko tool kaise milta hai.
10. **Qanoon:** Sirf ishara: invoice data, GDPR aur hosted service ke liye kya dekhna hoga.

## Qaiday

- Sirf muft public web research. Paid tool, account ya kisi insaan se rabta nahin.
- Har fact ke saath link aur tareekh, aur label: `Pakka` (official, primary ya do alag source), `Andaza` (ek kamzor source ya apna nateeja), `Owner se tasdeeq`. Jo na mile, woh `Pending`.
- Asal logon ke naam, number ya pate search mein nahin.
- Repo mein kuch commit ya badal na karo. Report repo se bahar ek file mein do aur owner ko de do.

## Report Ki Shakal

1. Khulasa (10 lines)
2. Har sawal (1–10) ka jawab, labels aur sources ke saath
3. Tajweezein: V1 mein kya, baad mein kya, kya nahin
4. Sab se bare risks (3–5)
5. Jo nahin mila
6. Sources (link aur tareekh)
