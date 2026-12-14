Document Status: Draft (P0 ki had tak, 2026-12-14).

# Qaiday Aur Statuses

Asal: [product design](00-product-design.md) section 7 aur [ADR-003](../decisions/ADR-003-v1-hadein.md). Technical tafseel: [04-api-contracts](../architecture/04-api-contracts.md).

## Qaiday

| ID | Qaida | P0 | Label |
| --- | --- | --- | --- |
| BR-01 | Jo jaanch mukammal na chali, woh kabhi PASS nahin (`INCOMPLETE`, exit 3). Schema check na chal saka to bhi PASS nahin. | Haan | `Approved` |
| BR-02 | Profile ya version supported nahin to `UNSUPPORTED` (exit 4); invoice kisi doosri service ko nahin jati. | Haan | `Approved` |
| BR-03 | Rules cache mein na hon, ya hash na mile, to check nahin chalta (exit 5), saaf message aur `ispan rules fetch` ka command. `check` khud download nahin karta. | Haan | `Approved` |
| BR-04 | XML kharab, file na mile, khaali folder, ya ghalat option → exit 2, masla kahan hai. | Haan | `Approved` |
| BR-05 | Sirf warnings → PASS (exit 0), warnings report mein. Koi fatal → FAIL (exit 1). | Haan | `Approved` |
| BR-06 | Batch ka exit code sab se bura: 5 > 4 > 3 > 2 > 1 > 0. Har file ka alag verdict aur aakhir mein ginti. | Haan | `Approved` |
| BR-07 | Rule ki apni wazahat na ho to asal rule text aur "wazahat abhi nahin"; andaze ka fix kabhi nahin. | Haan | `Approved` |
| BR-08 | Report hamesha profile, profile version, engine version aur rules hash dikhaye. | Haan | `Approved` |
| BR-09 | Hassas values (naam, pata, VAT ID, IBAN, account, email, phone) default masked, har output mein. | Haan | `Approved` |
| BR-10 | Invoice ki koi copy disk par nahin; logs, panic aur errors mein invoice ka matn ya values nahin. | Haan | `Approved` |
| BR-11 | P0 mein `--profile` lazmi; invoice se profile ka andaza nahin. | Haan | `Approved` (D-04, owner 2026-12-14) |
| BR-12 | Rules ka version aur hash `rules-pack` ke metadata se pinned; doosra hash qabool nahin. | Haan | `Approved` |

## Document Ka Verdict

Har document ka ek verdict; ek dafa tay ho kar nahin badalta.

| Verdict | Kab | Exit code mein hissa |
| --- | --- | --- |
| `PASS` | Sab checks mukammal, koi fatal nahin | 0 |
| `FAIL` | Sab checks mukammal, kam az kam ek fatal ya schema error | 1 |
| `INPUT_ERROR` | Parh na saka, XML nahin, kharab XML | 2 |
| `INCOMPLETE` | Engine ne koi hissa nahin chalaya ya engine fail | 3 |
| `UNSUPPORTED` | Profile, version ya document type (maslan Credit Note P0 mein) supported nahin | 4 |

Run ki satah par: `RULES_ERROR` (exit 5) jab rules load hi na hon; tab koi document check nahin hota.

Tarteeb (jaanch ka silsila): input parhna → (`INPUT_ERROR`) → document type pehchanna → (`UNSUPPORTED`) → engine → (`INCOMPLETE`) → findings → `FAIL` / `PASS`.

## Rules Cache Ki Haalat

`missing` → `ispan rules fetch` → `ready` (hash mila). Fetch fail ya hash ghalat → `missing` hi rehta hai (aadha cache kabhi nahin). P0 mein `update` aur `use` nahin.
