Document Status: Locked (record, 2026-12-22)

# Gap-Finder: CLI V1 (PRD Aur Architecture)

- **Mode:** `prd` + `architecture`, sirf V1 ka hissa. **Kis ne:** Claude, jis ne yahi docs likhe; is liye aazaad jaanch nahin. Codex merge se pehle dobara dekhe.
- **Bunyaad:** [phase-01 roadmap](../roadmap/phase-01-roadmap.md), [ADR-008](../decisions/ADR-008-cli-v1.md), PRD 01–05, architecture 00–05, [engine test](claude-engine-test-v1-2026-12-22.md).

## 1. Khulasa

1. 1 Blocker aur 9 Important mile; sab docs mein band. 3 Minor bhi. Koi khula nahin.
2. Sab se bari baat: GitHub Actions ka artifact public repo mein har user utaar sakta hai, yani "sirf artifact" bhi shaya karna hota. Ab upload hai hi nahin.
3. 2027-02-22 ko default version badalne se hamare apne tests toot jate. Ab tests poora version likhenge.
4. KoSIT har kuch mahine nayi configuration deta hai; engine ki nayi pins ka kaam baar baar aayega.
5. Gate: paas. Owner ne chaaron faisle 2026-12-22 ko manzoor kiye.

## 2. Owner Ke Sawal

ADR-008 ke V1-A (3.1.0 ka raasta), V1-B (support report, EN16931 akela aur CII baad mein), V1-C (ghalat profile par `FAIL`), V1-D (default version tareekh se). Options aur tajweez wahin.

## 3. Findings

| ID | Gap | Saboot aur asar | Darja | Yaqeen | Hal, kahan |
| --- | --- | --- | --- | --- | --- |
| GV-01 | "Sirf CI artifact" bhi shaya karna hai | Repo public; artifact signed-in user utaar sakta hai. OpenPeppol ke jawab se pehle release ban jati | Blocker | `Pakka` | Upload nahin: roadmap V1-09, 01 "CI V1" |
| GV-02 | Tests 2027-02-22 ko khud toot jate | `--profile peppol` ka default tareekh se (BR-14); golden aur `scripts/p0_*.py` bina version ke | Important | `Pakka` | Roadmap V1-05 |
| GV-03 | XRechnung "3.0.2" akela version nahin batata | KoSIT ki 2023-07 se 2026-08 tak ki configurations sab 3.0.x; do machinon par alag nateeja, wajah chhupi | Important | `Pakka` | 02 profiles.toml: configuration ki tareekh report mein |
| GV-04 | Agli KoSIT configuration ka kaam kisi unit mein nahin | Pins engine ke andar; aadat ke mutabiq 2027 ke shuru mein | Important | `Shak` (tareekh) | ADR-008 Consequences; Phase 1 ke baad har release |
| GV-05 | V1-A mein doosra option chuna to units ka kya | Roadmap mein nahin tha | Important | `Pakka` | Roadmap "Tarteeb" |
| GV-06 | 593 wazahaton ka matn kaun jaanche | Machine sirf ID, BT aur had dekhti hai; ghalat fix user ko ghalat raaste par le jata | Important | `Pakka` | Roadmap "Wazahat ki jaanch" |
| GV-07 | XRechnung ka BT map kis se sabit ho | 02 ka saboot Peppol ki syntax binding hai; XRechnung mein woh file nahin | Important | `Pakka` | 02 "Wazahat V1" |
| GV-08 | `check_versions.py` engine ka hash `Cargo.lock` se leta hai | `path` crate ka hash wahan nahin rehta; check toot jata ya khaali ho jata | Important | `Pakka` (copy mein dekha) | Roadmap V1-01 |
| GV-09 | Windows aur macOS par `ispan` kabhi nahin chala | P0 sirf Linux CI aur Mac; cache folder, rename, rang | Important | `Pakka` | Roadmap V1-09 ki list; push chahiye |
| GV-10 | Wazahat pages ek rule ID ka ek page banate hain, files ab teen | Matn alag ho to page kaunsa dikhaye | Important | `Pakka` (W0 ka note) | 02 "Wazahat V1": ek jaisi shart = ek jaisa matn; W0 session ko note |
| GV-11 | XRechnung ki `mandatory_from` tasdeeq ke baghair likhi thi | Ek hi version hai, zaroorat hi nahin | Minor | `Pakka` | Hata di (02) |
| GV-12 | `rules update` se lagta hai naye versions khud milte hain | Pins binary mein hain | Minor | `Pakka` | 04: help mein saaf |
| GV-13 | XRechnung ka ek hi source, `projekte.kosit.org` | 2026-12-14 ko test machine se band tha, 2026-12-22 ko khula | Minor | `Pakka` | `--from-dir` maujood; CI mein P0 wali dobara koshish |

## 4. Spikes

| Kya | Nateeja |
| --- | --- |
| Patch `vendor/` se: fmt, clippy, tests, `cargo deny` | Pass (repo ki alag copy) |
| Patch ke saath `cargo install --git` | Chala |
| Peppol 3.0.22 aur 3.1.0 ek cache mein, asal download | Chala |
| Windows, macOS Intel | Baqi, V1-09 |

## 5. Theek Mila, Aur Jo Nahin Dekha

- **Theek:** har safar J1–J4, J6, J8 kisi flow, qaide aur unit tak; J5/J7 V1-B mein owner ke saamne. Exit codes 0–5 ka matlab wahi. Masking ke liye teeno packs ke messages dekhe: invoice ka hissa sirf element ka naam aur `@mimeCode`. KoSIT ki license Apache-2.0.
- **N/A:** account, sharing, sync, RTL, store, SMS ka kharcha, server.
- **Nahin dekha:** CII, asal invoices, memory, Windows ka code signing (Phase 3).

## 6. Tasalli

Do sweeps: pehla docs aur checklist se, doosra "22 February 2027 ka din" aur "ek saal ki dekh-bhaal" se. Doosre mein GV-02 aur GV-04 mile; us ke baad teesri nazar mein naya Blocker ya Important nahin.

## 7. Lessons Ki Tajweez

- Jo default tareekh se badalta ho, us par tests kabhi default istemal na karen.
- Public repo mein CI artifact ko "shaya nahin" mat maano.
