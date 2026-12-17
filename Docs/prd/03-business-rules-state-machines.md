Document Status: Draft (P0 ki had tak, 2026-12-14; dobara jaanch P0R-01/04/05 ke baad).

# Qaiday Aur Statuses

Asal: [product design](00-product-design.md) section 7 aur [ADR-003](../decisions/ADR-003-v1-hadein.md). Technical tafseel: [04-api-contracts](../architecture/04-api-contracts.md).

## Qaiday

| ID | Qaida | P0 | Label |
| --- | --- | --- | --- |
| BR-01 | Jo jaanch mukammal na chali, woh kabhi PASS nahin (`INCOMPLETE`, exit 3). Schema check na chal saka to bhi PASS nahin. | Haan | `Approved` |
| BR-02 | Maloom magar unsupported profile ya version: run ki satah par `NOT_SUPPORTED` (R3, exit 4), `documents` khaali. Document ka type supported nahin (maslan Credit Note, CII): us document ka verdict `UNSUPPORTED` (D5, exit 4). Dono haalat mein invoice kisi doosri service ko nahin jati ([04](../architecture/04-api-contracts.md#nateeja-ka-silsila-exit-code-kaise-tay-hota-hai)). | Haan | `Approved` |
| BR-03 | Rules cache mein na hon, ya hash na mile, to check nahin chalta (exit 5), saaf message aur `ispan rules fetch` ka command. `check` khud download nahin karta. | Haan | `Approved` |
| BR-04 | XML kharab, file na mile, khaali folder, ghalat option, UTF-8 ke ilawa encoding, DOCTYPE → exit 2, masla kahan hai. | Haan | `Approved`; encoding aur DOCTYPE `Approved` (P0G-02/04, ADR-005 F-03, owner 2026-12-14) |
| BR-05 | Sirf warnings → PASS (exit 0), warnings report mein. Koi fatal → FAIL (exit 1). | Haan | `Approved` |
| BR-06 | Batch ka exit code sab se bura: 5 > 4 > 3 > 2 > 1 > 0. Har file ka alag verdict aur aakhir mein ginti. | Haan | `Approved` |
| BR-07 | Rule ki apni wazahat na ho to asal rule text aur "wazahat abhi nahin"; andaze ka fix kabhi nahin. | Haan | `Approved` |
| BR-08 | Report hamesha profile, profile version, engine version aur rules ki pehchan dikhaye; rules load na hon to pehchan `null`, ghari nahin. Pehchan kis source se: BR-12. | Haan | `Approved` |
| BR-09 | Hassas values (naam, pata, VAT ID, IBAN, account, email, phone) default masked, har output mein. | Haan | `Approved` |
| BR-10 | Invoice ki koi copy disk par nahin; logs, panic aur errors mein invoice ka matn ya values nahin. | Haan | `Approved` |
| BR-11 | P0 mein `--profile` lazmi; invoice se profile ka andaza nahin. | Haan | `Approved` (D-04, owner 2026-12-14) |
| BR-12 | Rules ka version aur hash `einvoice-validator` ke pins se (akela authority); doosra qabool nahin. | Haan | `Approved` (P0G-03; pehle "rules-pack metadata"; ADR-005 F-04, owner 2026-12-14) |
| BR-13 | Masked mode mein report (text, JSON, stderr) mein file ya folder ka raasta nahin; entry ki pehchan `#n`. Raasta sirf `--show-values` par. | Haan | `Approved` (P0R-01; product design "Data Ki Hifazat" se sakht; ADR-005 F-07, owner 2026-12-14) |

## Document Ka Verdict

Har document ka ek verdict; ek dafa tay ho kar nahin badalta.

| Verdict | Kab | Exit code mein hissa |
| --- | --- | --- |
| `PASS` | Sab checks mukammal, koi fatal nahin | 0 |
| `FAIL` | Sab checks mukammal, kam az kam ek fatal ya schema error | 1 |
| `INPUT_ERROR` | Parh na saka, XML nahin, kharab XML | 2 |
| `INCOMPLETE` | Engine ne koi hissa nahin chalaya ya engine fail | 3 |
| `UNSUPPORTED` | Document ka type supported nahin (maslan Credit Note ya CII P0 mein; D5). Unsupported profile ya version document verdict nahin, run error `NOT_SUPPORTED` hai | 4 |

Run ki satah par (R6, exit 5) jab rules load hi na hon: `RULES_MISSING` (cache mein nahin), `RULES_CORRUPT` (cache kharab) ya `RULES_MISMATCH` (rules ya engine ka version profile se na mile); tab koi document check nahin hota. `RULES_ERROR` naam ka koi code nahin.

Tarteeb aur har marhale ka code: [04-api-contracts](../architecture/04-api-contracts.md#nateeja-ka-silsila-exit-code-kaise-tay-hota-hai) (run R1–R7, document D1–D8). Pehli rukawat hi nateeja.

## Rules Cache Ki Haalat

Teen haalatein: `missing`, `invalid` (kharab ya hash na mile), `ready`. `missing`/`invalid` → `ispan rules fetch` → `ready`. Fetch fail ho to aadha pack kabhi `ready` nahin; lekin `invalid` fetch ke beech ruk kar `missing` ban sakta hai (P0R-04, [04-api-contracts](../architecture/04-api-contracts.md#rules-fetch)). `check` marammat nahin karta. `ready` par fetch network nahin chhoota. P0 mein `update` aur `use` nahin.
