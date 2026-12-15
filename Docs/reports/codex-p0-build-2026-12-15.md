Document Status: In Use (2026-12-15)

# InvoiceSpan P0 build ki report

## P0-01 · 0.0.16 · 15 December 2026

Rust workspace aur dono CI jobs tayyar hain. Local jaanch pass hui. Push ke baad [GitHub par isi version ke checks](https://github.com/hafizahmedzia/invoicespan/commits/0.0.16/) mein `checks` aur `fetch-smoke` dono hare hona zaroori hai. P0-02 shuru nahin hua.

### Kya bana

- [ADR-004](../decisions/ADR-004-p0-prototype.md) ke D-01–03 ke mutabiq Rust 1.100.1, edition 2024, teen crates aur sirf 10 manzoor bahari dependencies seedhi lagayi hain. [Versions](../../versions.lock.json), [Cargo.lock](../../Cargo.lock) aur [CI](../../.github/workflows/ci.yml) saath hain. Python 3.11+ ka check sirf standard library istemal karta hai.
- `invoicespan` se `ispan` banta hai. CLI mein `clap` aur `invoicespan-core` hain. Tests mein `assert_cmd`, `predicates` aur `tempfile` hain. Filhaal help aur version milte hain. Invoice check ki koshish exit 2 deti hai.
- `invoicespan-core` se `invoicespan-rules`, `einvoice-validator`, `roxmltree`, `serde`, `serde_json` aur `thiserror` jurte hain. `invoicespan-rules` mein `serde` aur `toml` hain.
- [Clippy](../../clippy.toml) mein file likhne, banane, copy karne, OpenOptions se kholne aur temp folder lene ke chhe tareeqe mana hain. Lint teenon crates mein laagu hai. Yeh source ki jaanch hai. Disk par invoice na bachne ki poori runtime jaanch P0-03 mein hogi.

### Jaanch ka nateeja

| Jaanch | Local nateeja |
| --- | --- |
| `python3.11 scripts/check_versions.py` | Toolchain, manifests, lock aur 10 seedhi dependencies mil gayin. Engine mein sirf `fetch` hai. |
| `cargo fmt --all --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | Kul 6, chale 6, pass 6, fail 0, chhore 0 |
| `cargo deny check` | Advisories, bans, licenses aur sources pass. Test dependencies bhi license check mein shamil hain. |
| `gitleaks git . --redact` | Local history mein koi secret nahin mila. Commit se pehle staged files ki alag jaanch hai. |
| `fetch-smoke` | Alag integration jaanch pass. Khaali cache mein fetch aur naye process mein network band karke load, dono qadam pass. |

Cargo ne kuch targets mein abhi istemal na hone wali dependencies ki warnings di hain. In mein core, engine, thiserror aur serialization ke crates hain. Kuch sirf tests ya example mein istemal hote hain. Koi warning band nahin ki gayi.

**Tests aur Break-It**. CLI ke 3 tests mein version ka milaan, khaali input par exit 2 aur farzi file ka naam dikhaye ya file banaye baghair check se inkaar shamil hain. Core ke 2 tests workspace versions aur engine ki features dekhte hain. Rules ka 1 test us ki dependencies dekhta hai. Smoke test alag hai. [Roadmap](../roadmap/phase-00-roadmap.md#break-it) ke invoice, folder, XML, privacy aur conformance cases baad ke units ke hain. Unhein in 6 mein nahin gina.

### Engine aur rules ki jaanch

[Published engine 0.4.0](https://crates.io/crates/einvoice-validator/0.4.0) ka SHA-256 `36c8aa690ea73e43a4b74991dab223c9cfb229f02e20725770c75b43e2edcab0` hai. Default features band hain. `cargo tree -e features -i einvoice-validator` mein sirf `fetch` aaya. Built-in CEN aur PDF band rahe.

Local machine par official archive aur JAR alag download karke hashes milaye. Engine ne `from_dir` se in dono ko le kar khaali cache mein rules tayyar kiye. Doosre process mein macOS ne network roka. Engine ne Peppol 3.0.22 ka UBL 2.1 schema aur dono stylesheets unke pin se mila kar load kiye. GitHub ka job khaali cache aur engine ke apne network download se shuru hota hai. Yeh jaanch abhi kisi invoice ke sahi ya ghalat hone ka saboot nahin deti.

| Bahari file aur source | License ka record aur istemal | SHA-256 |
| --- | --- | --- |
| [Peppol BIS Billing 3.0.22](https://github.com/OpenPeppol/peppol-bis-invoice-3/tree/38d693d71d28d813781323a6ca97324edcc4d239) · [archive](https://codeload.github.com/OpenPeppol/peppol-bis-invoice-3/tar.gz/refs/tags/3.0.22) | License ki wazahat Pending. Machine par rules tayyar karne ke liye download. | 0bec0d84c444fd5afa3a4a2d6462e162afc157560bd100052b7e589bd94ebd13 |
| [CEN EN16931 UBL 1.3.16](https://github.com/OpenPeppol/peppol-bis-invoice-3/blob/3.0.22/rules/sch/CEN-EN16931-UBL.sch) | Usi archive ke andar Schematron header EUPL-1.2. Hash tayyar CEN XSLT ka hai. | 06a850a48703faa7e38cbcc7a8ded0f0645a941a0ee448598a02ae7197b86356 |
| [Maven Central · ph-schematron-isosch 10.3.1](https://repo.maven.apache.org/maven2/com/helger/schematron/ph-schematron-isosch/10.3.1/) | JAR mein Apache-2.0 aur NOTICE. Neeche di gayi chaar ISO files mein MIT notices hain. Sirf rules tayyar karne ke liye. | f87dbacccf4a896ca315851107b2099ee210f83418cda6f65e8b1b87e3720bc0 |
| Peppol UBL XSLT 3.0.22 | Cache mein bani. Istemal aur taqseem ki shartein Pending. | 8c318aad5a3fc1fc69897422e1d2f631d8894069be5ac20e3475c7e6a2b62aeb |

ISO files ke naam `iso_dsdl_include.xsl`, `iso_abstract_expand.xsl`, `iso_svrl_for_xslt2.xsl` aur `iso_schematron_skeleton_for_saxon.xsl` hain. OpenPeppol ki files, JAR aur tayyar rules repo ya CLI mein shamil nahin hain.

### License aur baqi khatre

- 15 December 2026 ko owner ki hidayat par OpenPeppol ko email ek baar bheji. Sent mein tasdeeq hui. Jawab ka intezar hai. Bahari pilot ruka hua hai. Yeh record qanooni manzoori nahin deta.
- [deny.toml](../../deny.toml) mein EUPL-1.2 sirf engine 0.4.0 ke liye hai. OASIS, UN/CEFACT aur W3C notices sirf engine aur `einvoice-xsd` 0.4.0 ke liye hain. Features band hone ke bawajood package ke license record ko barqarar rakha hai.
- **Faisla** — `webpki-roots` 1.0.12 ke certificate data ke liye CDLA-Permissive-2.0 ki chhoot sirf isi version par hai. Yeh `fetch` ke zariye aata hai. Poore workspace mein chhoot dene se doosre packages bhi baghair review ke guzar sakte the. Version badle to license dobara jaanch kar hi exception badlein.

### Dependency graph aur har package ka record

Neeche har row ka number us package ki pehchan hai. “Seedhe rishte” mein un rows ke number hain jin par woh package munhasir hai. Graph aur features `cargo metadata --locked --format-version 1` ke hain. Is mein tests, doosre platforms aur ghair faal options bhi aa sakte hain. Chalu features ka asal Cargo tree jadwal ke baad hai.

**D** ke 138 packages `cargo deny list` aur `cargo tree --workspace --target all` dono mein mile. In mein 3 local aur 135 bahari hain. **M** ke 20 sirf lock aur metadata mein hain. License ka poora izhar Cargo manifest se liya hai taa-ke AND aur OR ka farq nazar aaye. Saari 155 bahari `.crate` files ke SHA-256 [Cargo.lock](../../Cargo.lock) se milaye. Local crates ka registry checksum nahin hota.

| # | Crate aur version | Jaanch | Features | Seedhe rishte | License | SHA-256 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | invoicespan 0.0.16 | D | — | 2, 14, 26, 91, 125 | Apache-2.0 | local |
| 2 | invoicespan-core 0.0.16 | D | — | 3, 47, 105, 112, 115, 127 | Apache-2.0 | local |
| 3 | invoicespan-rules 0.0.16 | D | — | 112, 129 | Apache-2.0 | local |
| 4 | adler2 2.0.1 | D | — | — | 0BSD OR MIT OR Apache-2.0 | 320119579fcad9c21884f5c4861d16174d0e06250625266f50fe6898340abefa |
| 5 | aead 0.6.1 | D | — | 36, 73 | MIT OR Apache-2.0 | 1973cfbc1a2daf9cf550e74e1f088c28e7f7d8c1e1418fb6c9dc5184b7e84c99 |
| 6 | aes 0.9.4 | D | — | 25, 33, 34 | MIT OR Apache-2.0 | fc0fc36d7440d015b45468ba08a21e80e056ebbd014c611c6298bb7503e04bd1 |
| 7 | aes-gcm 0.11.1 | D | aes | 5, 6, 25, 38, 39, 65 | Apache-2.0 OR MIT | 7f2b8006a0c83f52b62ba44a97b58bf76fe2f70a329e588f67f89691d93d498f |
| 8 | aho-corasick 1.1.5 | D | perf-literal, std | 78 | Unlicense OR MIT | c982642fa9e8606056828ee9a8505737230110bb1099153c79efe865c59d12ba |
| 9 | anstream 1.0.1 | D | auto, default, wincon | 10, 11, 12, 13, 31, 74, 137 | MIT OR Apache-2.0 | 85c097ce94629611e0a15ef1078a2fe2ce3b4a0f4b44708e85eeb09dd5f188eb |
| 10 | anstyle 1.0.15 | D | default, std | — | MIT OR Apache-2.0 | 6c7a9e344b352bef7873e51ff425c2f90d5aa2a252db2b84289c93ff30beb3d7 |
| 11 | anstyle-parse 1.0.1 | D | default, utf8 | 137 | MIT OR Apache-2.0 | a0571a23d2188b4aae7adc1df454cc81d6232cf37674fa717ac119f6c74d0dc1 |
| 12 | anstyle-query 1.1.6 | D | — | 143 | MIT OR Apache-2.0 | 76a5cf9d05ffa9c878c447b33b069605e890ebcd36d2761f86367873c2ecaa7f |
| 13 | anstyle-wincon 3.0.12 | D | — | 10, 83, 143 | MIT OR Apache-2.0 | 2c2d00c1b2d84cef823d89d4da02ad8ff1e76c969e029da990b40f16dc834221 |
| 14 | assert_cmd 2.2.2 | D | — | 10, 20, 76, 91, 92, 93, 138 | MIT OR Apache-2.0 | 2aa3a22042e45de04255c7bf3626e239f450200fd0493c1e382263544b20aea6 |
| 15 | autocfg 1.5.2 | D | — | — | Apache-2.0 OR MIT | 107d767ae7f210ff0fc54d5c3a5b82d419af40bac5d038cc0a8a85c1c9720d0c |
| 16 | base16ct 1.0.0 | D | alloc | — | Apache-2.0 OR MIT | fd307490d624467aa6f74b0eabb77633d1f758a7b25f12bceb0b22e08d9726f6 |
| 17 | base64ct 1.8.3 | D | alloc | — | Apache-2.0 OR MIT | 2af50177e190e07a26ab74f8b1efbfe2ef87da2116221318cb1c2e82baf7de06 |
| 18 | bitflags 2.13.2 | D | std | — | MIT OR Apache-2.0 | 3ded4057c258ba199e2d26386d3af3780957ecaee6c4ef4041c6b4b8b97c0b06 |
| 19 | block-buffer 0.12.2 | D | zeroize | 71, 157 | MIT OR Apache-2.0 | b0f73270c90b44a606fe795a9343b4dcdde2ba004e100a2657480afc6c70dfd7 |
| 20 | bstr 1.14.0 | D | alloc, default, std, unicode | 78, 101, 113 | MIT OR Apache-2.0 | a680398c10c7bc0488067c4612226ea905a85f607134b69f3068d505d58c4214 |
| 21 | cc 1.14.0 | M | — | 61, 119 | MIT OR Apache-2.0 | e2c83b047f9bcb5587644e37662f4d130495e397921920a78a9f7508bb9f9fc9 |
| 22 | cfg-if 1.0.5 | D | — | — | MIT OR Apache-2.0 | 4e7648175b45a9a48536d676f68d918270699102aa8dab5496df06904c914600 |
| 23 | chacha20 0.10.2 | D | cipher, xchacha | 22, 25, 34 | MIT OR Apache-2.0 | 65c35e4b699c7e15ccbe7ee35c005e4fc0a278d22238a2857e6ce2dadeda1b06 |
| 24 | chacha20poly1305 0.11.0 | D | — | 5, 23, 25, 89 | Apache-2.0 OR MIT | 9b89e1c441e926b9c82a8d023f6e1b7ae0adcfaa7d621814e4d60789bac751cb |
| 25 | cipher 0.5.2 | D | block-buffer, stream-wrapper | 19, 36, 73 | MIT OR Apache-2.0 | e8cf2a2c93cd704877c0858356ed03480ff301ee950b43f1cbe4573b088bfa6c |
| 26 | clap 4.6.10 | D | color, default, derive, error-context, help, std, suggestions, usage | 27, 28 | MIT OR Apache-2.0 | 50066ca966813ca8957ee15361752f19424a8ff620dbe9c8993d9f99d99b04b3 |
| 27 | clap_builder 4.6.10 | D | color, error-context, help, std, suggestions, usage | 9, 10, 29, 122 | MIT OR Apache-2.0 | a0ed97c96ef4efb3cc84e09fa388df4463e7cc3224ec38d7b1d9e45749333590 |
| 28 | clap_derive 4.6.9 | D | default | 68, 96, 97, 124 | MIT OR Apache-2.0 | b4c174f11f949b9ca8c60580925e282b9cbd5454750e506f08648b2038080cd7 |
| 29 | clap_lex 1.1.2 | D | — | — | MIT OR Apache-2.0 | e0921b3876b3a1df8a1c9f912e7f94342458022c2e84288015893d83c4d62a79 |
| 30 | cmov 0.5.4 | D | — | — | Apache-2.0 OR MIT | 0c9ea0ac24bc397ab3c98583a3c9ba74fa56b09a4449bbe172b9b1ddb016027a |
| 31 | colorchoice 1.0.6 | D | — | — | MIT OR Apache-2.0 | 8f7f11958434c85b6efac08f8299dc08bd263184ce080232e2168940cda4368e |
| 32 | const-oid 0.10.3 | D | — | — | Apache-2.0 OR MIT | be95d4a884358a21a199689323c29e9256b4a1b315e22f183d155422041d3a9a |
| 33 | cpubits 0.1.1 | D | — | — | MIT OR Apache-2.0 | 15b85f9c39137c3a891689859392b1bd49812121d0d61c9caf00d46ed5ce06ae |
| 34 | cpufeatures 0.3.2 | D | — | 76 | MIT OR Apache-2.0 | 792875f53bfca91efff5671af88fdc4e2522c9f2252002f23045316c3aaaba4f |
| 35 | crypto-bigint 0.7.12 | D | alloc, hybrid-array, rand_core, subtle, zeroize | 33, 39, 71, 81, 99, 117, 123, 157 | Apache-2.0 OR MIT | c20ddcb723ddbfd26159cd407e040dcfd3b07b1021a0d9548a8a63d3bdd47ddd |
| 36 | crypto-common 0.2.2 | D | rand_core | 71, 99 | MIT OR Apache-2.0 | ce6e4c961d6cd6c9a86db418387425e8bdeaf05b3c8bc1411e6dca4c252f1453 |
| 37 | crypto-primes 0.7.2 | D | — | 35, 99 | Apache-2.0 OR MIT | 3633a51a39c69ebbaa4feaa694bd83d241e4093901c84a0963b19d9bb3f0cf8f |
| 38 | ctr 0.10.1 | D | — | 25 | MIT OR Apache-2.0 | baaca1c4b237092596f64d571e9db6ce4109c4ef9742e27590f1709594461f21 |
| 39 | ctutils 0.4.9 | D | subtle | 30, 123 | Apache-2.0 OR MIT | 46e5308b8efe0682b61acf9a49226e64aadfad52dfe9d6e21566550b0bc3ae13 |
| 40 | der 0.8.3 | D | alloc, oid, pem, std, zeroize | 32, 86, 157 | Apache-2.0 OR MIT | 6a996a108feb8b427a6e12fcf6af4aa83409b79d72c15337d7741368131ee004 |
| 41 | difflib 0.4.0 | D | — | — | MIT | 6184e33543162437515c2e2b48714794e37845ec9851711914eec9d308f6ebe8 |
| 42 | digest 0.11.3 | D | alloc, block-api, default, mac, oid, zeroize | 19, 32, 36, 39, 157 | MIT OR Apache-2.0 | f1dd6dbb5841937940781866fa1281a1ff7bd3bf827091440879f9994983d5c2 |
| 43 | ecdsa 0.17.1 | D | algorithm, der, digest | 40, 42, 55, 103, 120, 157 | Apache-2.0 OR MIT | b31635845eb6b8be1cc614f7362b617641f5cac177e88da15cc759461c832d53 |
| 44 | einvoice-bigint 0.4.0 | D | — | — | MIT | f715d7dbb97fe6332172df63fc7a1535e729cdfa3f5ff8783fde0ad588ea3737 |
| 45 | einvoice-schematron 0.4.0 | D | — | 49, 50, 51, 53, 54, 118 | MIT | bfa5f781df7ba572a80f0240d1f1499ad8351d90599ef186751c47bab097e00d |
| 46 | einvoice-svrl 0.4.0 | D | — | 105 | MIT | 1883501313554bb5f42a40b0d81a9cd7101f7a77b567bb31b948db3eaf41d4f5 |
| 47 | einvoice-validator 0.4.0 | D | fetch | 7, 24, 43, 45, 46, 49, 50, 51, 52, 53, 54, 64, 70, 79, 84, 85, 106, 108, 118, 140 | MIT AND EUPL-1.2 AND LicenseRef-OASIS-Copyright-Notice AND LicenseRef-UN-CEFACT-Copyright-Notice AND W3C-19980720 | 36c8aa690ea73e43a4b74991dab223c9cfb229f02e20725770c75b43e2edcab0 |
| 48 | einvoice-xdm 0.4.0 | D | — | 44, 100 | MIT | dd333537a27bf1fa38cbed7da33aaf01ab568a360147cdc9bd168038b8bece9f |
| 49 | einvoice-xml 0.4.0 | D | — | 78 | MIT | 4bfefb366a309bc0150039d3e873e159c585b2501cf281e9794a886dd487a3bd |
| 50 | einvoice-xpath 0.4.0 | D | — | — | MIT | 84ffe92c34dbb1010b51d0824bf36f5d95c1d19ad71f9fc92ecb8bfc7c86b5c2 |
| 51 | einvoice-xpath-eval 0.4.0 | D | — | 48, 49, 50 | MIT | 9609315646405998d681ae5ddf6f3cd5e740d427b03af342afc78c4e4e171344 |
| 52 | einvoice-xsd 0.4.0 | D | — | 49, 105 | MIT AND LicenseRef-OASIS-Copyright-Notice AND LicenseRef-UN-CEFACT-Copyright-Notice AND W3C-19980720 | 074f8e4b2ccb3f4423c265651ced90dd4c36e0c8752ab1659f987f2dcd056d03 |
| 53 | einvoice-xslt 0.4.0 | D | — | 50, 105 | MIT | dca3baf93e595738749e11677c8022e76ac12c7059f75e61bd5d710c34993387 |
| 54 | einvoice-xslt-exec 0.4.0 | D | — | 48, 50, 51, 53 | MIT | ec212a57c0ac1cc9de4c64f7ab693530161c4d03914791dd18b0a0ce7ffbcae3 |
| 55 | elliptic-curve 0.14.3 | D | arithmetic, digest, ecdh, ff, group, sec1 | 16, 35, 36, 42, 59, 66, 69, 71, 99, 111, 123, 157 | Apache-2.0 OR MIT | 900f37e7e18d74a2347389af6cd69e3a30d5cc9e697f40004865679aa75e9c7c |
| 56 | equivalent 1.0.3 | M | — | — | Apache-2.0 OR MIT | 00d174d5400e5e8fd687ad1049e2f578285fa914201b1af7e8b112a4546bd826 |
| 57 | errno 0.3.15 | D | std | 76, 145 | MIT OR Apache-2.0 | e35d6e78f4cebb90e51d543db8fe41528851d6deeef6ef21ebd4bfdc1e784776 |
| 58 | fastrand 2.5.0 | D | alloc, default, std | — | Apache-2.0 OR MIT | da7c62ceae207dd37ea5b845da6a0696c799f85e97da1ab5b7910be3c1c80223 |
| 59 | ff 0.14.0 | D | — | 99, 123 | MIT/Apache-2.0 | a1f686ab92a9fb0eaf188f6c6c87b89490baa6fdb0db4544ba4dc47f7942489f |
| 60 | fiat-crypto 0.3.0 | D | — | — | MIT OR Apache-2.0 OR BSD-1-Clause | 64cd1e32ddd350061ae6edb1b082d7c54915b5c672c389143b9a63403a109f24 |
| 61 | find-msvc-tools 0.1.18 | M | — | — | MIT OR Apache-2.0 | 4bdf85a5bc8b49a7a104626cda0d7687a65acf630529b5486b88f92a0d1160c1 |
| 62 | float-cmp 0.10.0 | D | default, num-traits, ratio | 81 | MIT | b09cf3155332e944990140d967ff5eceb70df778b34f77d8075db46e4704e6d8 |
| 63 | getrandom 0.2.17 | M | — | 22, 76, 139 | MIT OR Apache-2.0 | ff2abc00be7fca6ebc474524697ae276ad847ad0a6b3faa4bcb027e9a4614ad0 |
| 64 | getrandom 0.4.4 | D | — | 22, 76, 98 | MIT OR Apache-2.0 | 5f75376cdd048a779756122d303fbc591883b726d51683b0d6f681990d188f3f |
| 65 | ghash 0.6.0 | D | — | 90 | Apache-2.0 OR MIT | 2eecf2d5dc9b66b732b97707a0210906b1d30523eb773193ab777c0c84b3e8d5 |
| 66 | group 0.14.0 | D | — | 59, 99, 123 | MIT/Apache-2.0 | 7fd1a1c7a5206c5b7a3f5a0d7ccd3ff85d0c8f5133d62a02680255b0004af5f4 |
| 67 | hashbrown 0.17.2 | M | — | — | MIT OR Apache-2.0 | 735eaa21a6a5ffb2e84362faaeb90c05ba8e19797ca30428478cb6ea3a4921bc |
| 68 | heck 0.5.0 | D | — | — | MIT OR Apache-2.0 | 2304e00983f87ffb38b55b444b5e3b60a884b5d30c0fca7d82fe33449bbe55ea |
| 69 | hkdf 0.13.0 | D | — | 70 | MIT OR Apache-2.0 | 4aaa26c720c68b866f2c96ef5c1264b3e6f473fe5d4ce61cd44bbe913e553018 |
| 70 | hmac 0.13.0 | D | zeroize | 42 | MIT OR Apache-2.0 | 6303bc9732ae41b04cb554b844a762b4115a61bfaa81e3e83050991eeb56863f |
| 71 | hybrid-array 0.4.16 | D | subtle, zeroize | 123, 133, 157 | MIT OR Apache-2.0 | bddab54b28b8a2c2c8b5c976a5a325b3f166910cf5b0f64f0a415e9317072a89 |
| 72 | indexmap 2.15.0 | M | std | 56, 67 | Apache-2.0 OR MIT | 79f7d9f3c5adb32b20c91a75e49ba642d67cf8a0c3df7432e685f2bfefa14b78 |
| 73 | inout 0.2.6 | D | — | 71 | MIT OR Apache-2.0 | 3a580c13f0ffc335ef42dd3f6b1a41b726051c5e1656d9a3aa6fddb3c5dfbbf9 |
| 74 | is_terminal_polyfill 1.70.2 | D | default | — | MIT OR Apache-2.0 | a6cb138bb79a146c1bd460005623e142ef0181e3d0219cb493e02f7d08a35695 |
| 75 | itoa 1.0.19 | D | — | — | MIT OR Apache-2.0 | 3bd1574e617a9a6c1f8f8181bd7e841e1f20e4277607ef28945765188d6284d4 |
| 76 | libc 0.2.191 | D | default, std | — | MIT OR Apache-2.0 | 65cd87c9a6d60536580b316ad985726104730a5151c99845f2490428ef91240a |
| 77 | linux-raw-sys 0.12.1 | D | auxvec, elf, errno, general, ioctl, no_std | — | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 32a66949e030da00e8c7d4434b251670a91556f4144941d37452769c25d58a53 |
| 78 | memchr 2.8.4 | D | alloc, default, std | — | Unlicense OR MIT | 4566d79b1fa17cb1520b5ec00f8d8865b2121b8e2e27a6ebbac504f45d86eb36 |
| 79 | miniz_oxide 0.9.1 | D | default, with-alloc | 4 | MIT OR Zlib OR Apache-2.0 | b63fbc4a50860e98e7b2aa7804ded1db5cbc3aff9193adaff57a6931bf7c4b4c |
| 80 | normalize-line-endings 0.3.0 | D | — | — | Apache-2.0 | 61807f77802ff30975e01f4f071c8ba10c022052f98b3294119f3e615d13e5be |
| 81 | num-traits 0.2.19 | D | — | 15 | MIT OR Apache-2.0 | 071dfc062690e90b734c0b2273ce72ad0ffa95f0c74596bc250dcfd960262841 |
| 82 | once_cell 1.21.4 | D | alloc, race, std | — | MIT OR Apache-2.0 | 9f7c3e4beb33f85d45ae3e3a1792185706c8e16d043238c593331cc7cd313b50 |
| 83 | once_cell_polyfill 1.70.2 | D | default | — | MIT OR Apache-2.0 | 384b8ab6d37215f3c5301a95a4accb5d64aa607f1fcb26a11b5303878451b4fe |
| 84 | p256 0.14.0 | D | arithmetic, digest, ecdh, ecdsa, ecdsa-core, sha2, sha256 | 43, 55, 94, 95, 118 | Apache-2.0 OR MIT | d2c9239b2dbc807adbbe147e8cf72ea7450c3a0aabe62cb8e75ff4ec22e1f72a |
| 85 | p384 0.14.0 | D | arithmetic, digest, ecdh, ecdsa, ecdsa-core, sha2, sha384 | 43, 55, 60, 94, 95, 118 | Apache-2.0 OR MIT | d17b851e6b3e378ab4ecb07fa2ed23f4d15f075735f8fec9fa1e7bdce5f8301f |
| 86 | pem-rfc7468 1.0.0 | D | alloc | 17 | Apache-2.0 OR MIT | a6305423e0e7738146434843d1694d621cce767262b2a86910beab705e4493d9 |
| 87 | pkcs1 0.8.0 | D | alloc, pem, std, zeroize | 40, 121 | Apache-2.0 OR MIT | 6250dd7321adbe93d12b750aee0ced159fd13e77f625edcdf1cb6f83cd99f650 |
| 88 | pkcs8 0.11.0 | D | alloc, pem, std | 40, 121 | Apache-2.0 OR MIT | 451913da69c775a56034ea8d9003d27ee8948e12443eae7c038ba100a4f21cb7 |
| 89 | poly1305 0.9.1 | D | — | 34, 135 | Apache-2.0 OR MIT | 6e2d0073b297041425c7c3df6eb4792d598a15323fe63346852b092eca02904c |
| 90 | polyval 0.7.3 | D | hazmat | 33, 34, 135 | Apache-2.0 OR MIT | f0fa31d631f2b2cb2a544d0aa321ce847a94764d701ca2becc411138b93d49cd |
| 91 | predicates 3.1.4 | D | color, default, diff, float-cmp, normalize-line-endings, regex | 10, 41, 62, 80, 92, 100 | MIT OR Apache-2.0 | ada8f2932f28a27ee7b70dd6c1c39ea0675c55a36879ab92f3a715eaa1e63cfe |
| 92 | predicates-core 1.0.10 | D | — | — | MIT OR Apache-2.0 | cad38746f3166b4031b1a0d39ad9f954dd291e7854fcc0eed52ee41a0b50d144 |
| 93 | predicates-tree 1.0.13 | D | — | 92, 126 | MIT OR Apache-2.0 | d0de1b847b39c8131db0467e9df1ff60e6d0562ab8e9a16e568ad0fdb372e2f2 |
| 94 | primefield 0.14.0 | D | — | 35, 36, 59, 99, 123, 157 | Apache-2.0 OR MIT | c555a6e4eb7d4e158fcb028c835c3b8642206ddc279b5c6b202ef9a8bdb592f4 |
| 95 | primeorder 0.14.0 | D | — | 55, 94, 156 | Apache-2.0 OR MIT | 5c9f42978c78a00e3d68f69fc03e57a234debae69da4020a4fb588fcdcd07b06 |
| 96 | proc-macro2 1.0.107 | D | default, proc-macro | 134 | MIT OR Apache-2.0 | 985e7ec9bb745e6ce6535b544d84d6cd6f7ad8bd711c398938ae983b91a766d9 |
| 97 | quote 1.0.47 | D | default, proc-macro | 96 | MIT OR Apache-2.0 | 1fbf4db142a473a8d80c26bbf18454ed458bf8d26c8219c331daecfdbd079001 |
| 98 | r-efi 7.2.0 | D | — | — | MIT OR Apache-2.0 OR LGPL-2.1-or-later | 985ede7b27e96936c369ba18787c9178af0ef38d130792fc88e936242a7071c4 |
| 99 | rand_core 0.10.1 | D | — | — | MIT OR Apache-2.0 | 63b8176103e19a2643978565ca18b50549f6101881c443590420e4dc998a3c69 |
| 100 | regex 1.13.2 | D | default, perf, perf-backtrack, perf-cache, perf-dfa, perf-inline, perf-literal, perf-onepass, std, unicode, unicode-age, unicode-bool, unicode-case, unicode-gencat, unicode-perl, unicode-script, unicode-segment | 8, 78, 101, 102 | MIT OR Apache-2.0 | 9807af0e638c12e753aa1b4e601791bf2a8f71274023c8bbeec12fc149950857 |
| 101 | regex-automata 0.4.19 | D | alloc, dfa-onepass, dfa-search, hybrid, meta, nfa-backtrack, nfa-pikevm, nfa-thompson, perf-inline, perf-literal, perf-literal-multisubstring, perf-literal-substring, std, syntax, unicode, unicode-age, unicode-bool, unicode-case, unicode-gencat, unicode-perl, unicode-script, unicode-segment, unicode-word-boundary | 8, 78, 102 | MIT OR Apache-2.0 | 41d60ef07df457506a0a1a2073112eb4aae5733dbd2813c3da77d1b0fd441158 |
| 102 | regex-syntax 0.8.12 | D | default, std, unicode, unicode-age, unicode-bool, unicode-case, unicode-gencat, unicode-perl, unicode-script, unicode-segment | — | MIT OR Apache-2.0 | d902046e6a28a1e4c3cab97258a0ce11e994903f01c2d97a9447a0b3df85f4f6 |
| 103 | rfc6979 0.6.0 | D | — | 35, 70 | Apache-2.0 OR MIT | b4a459cddafb3fe76b31fd8f1108007566c40301feb64dc7b54656eb7388172b |
| 104 | ring 0.17.14 | M | alloc | 21, 22, 63, 76, 136, 144 | Apache-2.0 AND ISC | a4689e6c2294d81e88dc6261c768b63bc4fcdb852be6d1352498b114f61383b7 |
| 105 | roxmltree 0.21.3 | D | default, positions, std | 78 | MIT OR Apache-2.0 | 4a9cd7b33b8883867a277a43930e18c9ba8a6e0c4950fddc95e4bab50609787a |
| 106 | rsa 0.10.0 | D | encoding, pkcs1v15, std | 32, 35, 36, 37, 42, 70, 87, 88, 99, 118, 120, 121, 157 | MIT OR Apache-2.0 | 23e77fd77e0dea28b3011fd62d15445b7de7959333b0276d930e03be0f755699 |
| 107 | rustix 1.1.6 | D | alloc, default, fs, std | 18, 57, 76, 77, 145 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | e5e76742e5294153d4dde1207dbec5bdd81eef6fabdc0d2118babadabfd858aa |
| 108 | rustls 0.23.49 | D | custom-provider, std, tls12 | 82, 109, 110, 123, 157 | Apache-2.0 OR ISC OR MIT | 4f50569e424c72a5b49c9f321ca3ecde65f8eb362d4e4c97d651575eb6bec11f |
| 109 | rustls-pki-types 1.16.0 | D | alloc, default, std | 157 | MIT OR Apache-2.0 | 102f35f7de7b06d8c61f1cff6592f5253e0dea431c74867aad5dfd70f44663fb |
| 110 | rustls-webpki 0.103.17 | D | alloc, std | 104, 109, 136 | ISC | e3a0760a887c14823fca5a1c970b01d47c328c696c0c64829d1df50e8f853fd5 |
| 111 | sec1 0.8.1 | D | ctutils, default, der, point, subtle, zeroize | 16, 39, 40, 71, 123, 157 | Apache-2.0 OR MIT | d56d437c2f19203ce5f7122e507831de96f3d2d4d3be5af44a0b0a09d8a80e4d |
| 112 | serde 1.0.230 | D | alloc, default, derive, serde_derive, std | 113, 114 | MIT OR Apache-2.0 | 8437a8b4601ee770ce0c773480d21c760ee62f8fd64acfa662c4ab70a984f7a9 |
| 113 | serde_core 1.0.230 | D | alloc, result, std | 114 | MIT OR Apache-2.0 | 10d1b8f4d9b0d838d1d99669695e4f1624eee663c864b8082bf19e9ee97d9d28 |
| 114 | serde_derive 1.0.230 | D | default | 96, 97, 124 | MIT OR Apache-2.0 | b0ae7ca74a3d1f19b1f0505dd53c9be96d8f4b54175516764124da7422cfb85e |
| 115 | serde_json 1.0.157 | D | default, std | 75, 78, 112, 113, 158 | MIT OR Apache-2.0 | debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc |
| 116 | serde_spanned 1.1.3 | D | alloc, serde, std | 113 | MIT OR Apache-2.0 | 9c187e0a369471c550af028cba56d4f4fa2a489ad28151ae95a4d340a2a8b782 |
| 117 | serdect 0.4.3 | M | alloc | 16, 112 | Apache-2.0 OR MIT | 66cf8fedced2fcf12406bcb34223dffb92eaf34908ede12fed414c82b7f00b3e |
| 118 | sha2 0.11.3 | D | alloc, default, oid, zeroize | 22, 34, 42 | MIT OR Apache-2.0 | 820083d430c52864bf834423fc988cbcf61685d6f9d22a765a64e3f6cfe3521c |
| 119 | shlex 2.0.1 | M | default, std | — | MIT OR Apache-2.0 | f8fadd59c855ef2080decdef8ff161eb6661b86933c9d82e5ba29dc602a55aba |
| 120 | signature 3.0.0 | D | alloc, digest, rand_core | 42, 99 | Apache-2.0 OR MIT | 28d567dcbaf0049cb8ac2608a76cd95ff9e4412e1899d389ee400918ca7537f5 |
| 121 | spki 0.8.1 | D | alloc, pem, std | 17, 40 | Apache-2.0 OR MIT | 7ef958a98b9d5da290cfc78946e9f3e61e1e62a18db0d92cac0b83cc161491a9 |
| 122 | strsim 0.11.1 | D | — | — | MIT | 7da8b5736845d9f2fcb837ea5d9e2628564b3b043a70948a3f0b778838c5fb4f |
| 123 | subtle 2.6.1 | D | const-generics, i128 | — | BSD-3-Clause | 13c2bddecc57b384dee18652358fb23172facb8a2c51ccc10d74c157bdea3292 |
| 124 | syn 3.0.10 | D | clone-impls, default, derive, full, parsing, printing, proc-macro | 96, 97, 134 | MIT OR Apache-2.0 | 4ae9ccbea3a7b0b09443036490c8f34a8b1b760fd345e5c0dae0aac718faea79 |
| 125 | tempfile 3.27.0 | D | default, getrandom | 58, 64, 82, 107, 145 | MIT OR Apache-2.0 | 32497e9a4c7b38532efcdebeef879707aa9f794296a4f0244f6f69e9bc8574bd |
| 126 | termtree 0.5.1 | D | — | — | MIT | 8f50febec83f5ee1df3015341d8bd429f2d1cc62bcba7ea2076759d315084683 |
| 127 | thiserror 2.0.21 | D | default, std | 128 | MIT OR Apache-2.0 | 09e52cb86a36cede5cb101bf8908837b3e4c6e5e59fe7fd85c23fb56200d189e |
| 128 | thiserror-impl 2.0.21 | D | — | 96, 97, 124 | MIT OR Apache-2.0 | fe5197923287db20a58125f0bc85c062f7f2c892de97b18c356f9efb14b28524 |
| 129 | toml 1.2.3+spec-1.1.0 | D | default, display, parse, serde, std | 72, 113, 116, 130, 131, 132, 155 | MIT OR Apache-2.0 | 26b1f26e9485c1fa43ee89fe76e9f3fb9e2e52bb227f8594b4d687496b83d073 |
| 130 | toml_datetime 1.1.3+spec-1.1.0 | D | alloc, serde, std | 113 | MIT OR Apache-2.0 | 173f25c883cd2176a2d8212155638c0a60d484a9d84546d270866f40f56b6e49 |
| 131 | toml_parser 1.1.7+spec-1.1.0 | D | alloc, std | 155 | MIT OR Apache-2.0 | 0bb28d6e049a9766c3bd91a8326e6179f5b132dec87906bb97018ef7a2f3431a |
| 132 | toml_writer 1.2.0+spec-1.1.0 | D | alloc, std | — | MIT OR Apache-2.0 | 009dbb7700f11c55ef83aebbe4c0e9cf1f1ac0844bd8d6f00dc38f302026e13a |
| 133 | typenum 1.20.1 | D | const-generics | — | MIT OR Apache-2.0 | b6f5e870be6c3b371b77fe0ee0bafb859fa4964b4404c27de1d380043c4dda20 |
| 134 | unicode-ident 1.0.27 | D | — | — | (MIT OR Apache-2.0) AND Unicode-3.0 | a2c754d6c33795a1c324727428e5a7dedb5b06195f9890bdbcba760d3e246563 |
| 135 | universal-hash 0.6.1 | D | — | 36, 39 | MIT OR Apache-2.0 | f4987bdc12753382e0bec4a65c50738ffaabc998b9cdd1f952fb5f39b0048a96 |
| 136 | untrusted 0.9.0 | D | — | — | ISC | 8ecb6da28b8a351d773b68d5825ac39017e680750f980f3a1a85cd8dd28a47c1 |
| 137 | utf8parse 0.2.2 | D | default | — | Apache-2.0 OR MIT | 06abde3611657adf66d383f00b093d7faecc7fa57071cce2578660c9f1010821 |
| 138 | wait-timeout 0.2.1 | D | — | 76 | MIT/Apache-2.0 | 09ac3b126d3914f9849036f826e054cbabdc8519970b8998ddaf3b5bd3c65f11 |
| 139 | wasi 0.11.1+wasi-snapshot-preview1 | M | — | — | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | ccf3ec651a847eb01de73ccad15eb7d99f80485de043efb2f370cd654f4ea44b |
| 140 | webpki-roots 1.0.12 | D | — | 109 | CDLA-Permissive-2.0 | 7265c9301c16a8711c992c2d8da90ee77ef54b1ed51482d6dfeb00dc756b1297 |
| 141 | windows-link 0.101.0 | D | — | — | MIT OR Apache-2.0 | f4e57b2aae53a240c62b65069a63eaf8d5fa747f5d0d8e670c5210a98847bce4 |
| 142 | windows-link 0.2.1 | D | — | — | MIT OR Apache-2.0 | f0805222e57f7521d6a62e36fa9163bc891acd422f971defe97d64e70d0a4fe5 |
| 143 | windows-sys 0.101.0 | D | Win32, Win32_Foundation, Win32_System, Win32_System_Console, default | 141 | MIT OR Apache-2.0 | eed2df9f5f458664c87437f6758f0d93085b06433bf66b2b84c23c19f3d2012c |
| 144 | windows-sys 0.52.0 | M | Win32, Win32_Foundation, Win32_System, Win32_System_Threading, default | 146 | MIT OR Apache-2.0 | 282be5f36a8ce781fad8c8ae18fa3f9beff57ec1b52cb3de0789201425d9a33d |
| 145 | windows-sys 0.61.2 | D | Win32, Win32_Foundation, Win32_Networking, Win32_Networking_WinSock, Win32_Storage, Win32_Storage_FileSystem, Win32_System, Win32_System_Diagnostics, Win32_System_Diagnostics_Debug, default | 142 | MIT OR Apache-2.0 | ae137229bcbd6cdf0f7b80a31df61766145077ddf49416a728b02cb3921ff3fc |
| 146 | windows-targets 0.52.6 | M | — | 147, 148, 149, 150, 151, 152, 153, 154 | MIT OR Apache-2.0 | 9b724f72796e036ab90c1021d4780d4d3d648aca59e491e6b98e725b84e99973 |
| 147 | windows_aarch64_gnullvm 0.52.6 | M | — | — | MIT OR Apache-2.0 | 32a4622180e7a0ec044bb555404c800bc9fd9ec262ec147edd5989ccd0c02cd3 |
| 148 | windows_aarch64_msvc 0.52.6 | M | — | — | MIT OR Apache-2.0 | 09ec2a7bb152e2252b53fa7803150007879548bc709c039df7627cabbd05d469 |
| 149 | windows_i686_gnu 0.52.6 | M | — | — | MIT OR Apache-2.0 | 8e9b5ad5ab802e97eb8e295ac6720e509ee4c243f69d781394014ebfe8bbfa0b |
| 150 | windows_i686_gnullvm 0.52.6 | M | — | — | MIT OR Apache-2.0 | 0eee52d38c090b3caa76c563b86c3a4bd71ef1a819287c19d586d7334ae8ed66 |
| 151 | windows_i686_msvc 0.52.6 | M | — | — | MIT OR Apache-2.0 | 240948bc05c5e7c6dabba28bf89d89ffce3e303022809e73deaefe4f6ec56c66 |
| 152 | windows_x86_64_gnu 0.52.6 | M | — | — | MIT OR Apache-2.0 | 147a5c80aabfbf0c7d901cb5895d1de30ef2907eb21fbbab29ca94c5b08b1a78 |
| 153 | windows_x86_64_gnullvm 0.52.6 | M | — | — | MIT OR Apache-2.0 | 24d5b23dc417412679681396f2b49f3de8c1473deb516bd34410872eff51ed0d |
| 154 | windows_x86_64_msvc 0.52.6 | M | — | — | MIT OR Apache-2.0 | 589f6da84c646204747d1270a2a5661ea66ed1cced2631d546fdfb155959f9ec |
| 155 | winnow 1.0.5 | D | — | — | MIT | 8c3b93199df0ab874cdf0c6a94f0a0dc3423fe41f1cafb62b8bd7b1deb277aef |
| 156 | wnaf 0.14.1 | D | — | 59, 66, 71, 94 | Apache-2.0 OR MIT | 795ca18b3fdb5e62bf982199278341ddcf7ebf7d32e25e212ad05d496e95f6fa |
| 157 | zeroize 1.9.2 | D | alloc, default | — | Apache-2.0 OR MIT | 85ccff8a4805aba1eaa4cd4afcd49f7557dd2cf5fd79ffc37f8959466effc5aa |
| 158 | zmij 1.0.23 | D | — | — | MIT | 29666d0abbfad1e3dc4dcf6144730dd3a3ab225bbbdac83319345b1b44ccfc1b |

<details>
<summary>cargo tree -e features -p invoicespan · poora nateeja, local raaste mukhtasar hain</summary>

```text
invoicespan v0.0.16 (./cli)
├── clap feature "default"
│   ├── clap v4.6.10
│   │   ├── clap_builder v4.6.10
│   │   │   ├── anstyle feature "default"
│   │   │   │   ├── anstyle v1.0.15
│   │   │   │   └── anstyle feature "std"
│   │   │   │       └── anstyle v1.0.15
│   │   │   ├── anstream feature "default"
│   │   │   │   ├── anstream v1.0.1
│   │   │   │   │   ├── anstyle feature "default" (*)
│   │   │   │   │   ├── anstyle-parse feature "default"
│   │   │   │   │   │   ├── anstyle-parse v1.0.1
│   │   │   │   │   │   │   └── utf8parse feature "default"
│   │   │   │   │   │   │       └── utf8parse v0.2.2
│   │   │   │   │   │   └── anstyle-parse feature "utf8"
│   │   │   │   │   │       └── anstyle-parse v1.0.1 (*)
│   │   │   │   │   ├── utf8parse feature "default" (*)
│   │   │   │   │   ├── anstyle-query feature "default"
│   │   │   │   │   │   └── anstyle-query v1.1.6
│   │   │   │   │   ├── colorchoice feature "default"
│   │   │   │   │   │   └── colorchoice v1.0.6
│   │   │   │   │   └── is_terminal_polyfill feature "default"
│   │   │   │   │       └── is_terminal_polyfill v1.70.2
│   │   │   │   ├── anstream feature "auto"
│   │   │   │   │   └── anstream v1.0.1 (*)
│   │   │   │   └── anstream feature "wincon"
│   │   │   │       └── anstream v1.0.1 (*)
│   │   │   ├── clap_lex feature "default"
│   │   │   │   └── clap_lex v1.1.2
│   │   │   └── strsim feature "default"
│   │   │       └── strsim v0.11.1
│   │   └── clap_derive feature "default"
│   │       └── clap_derive v4.6.9 (proc-macro)
│   │           ├── heck feature "default"
│   │           │   └── heck v0.5.0
│   │           ├── proc-macro2 feature "default"
│   │           │   ├── proc-macro2 v1.0.107
│   │           │   │   └── unicode-ident feature "default"
│   │           │   │       └── unicode-ident v1.0.27
│   │           │   └── proc-macro2 feature "proc-macro"
│   │           │       └── proc-macro2 v1.0.107 (*)
│   │           ├── quote feature "default"
│   │           │   ├── quote v1.0.47
│   │           │   │   └── proc-macro2 v1.0.107 (*)
│   │           │   └── quote feature "proc-macro"
│   │           │       ├── quote v1.0.47 (*)
│   │           │       └── proc-macro2 feature "proc-macro" (*)
│   │           ├── syn feature "default"
│   │           │   ├── syn v3.0.10
│   │           │   │   ├── proc-macro2 v1.0.107 (*)
│   │           │   │   ├── quote v1.0.47 (*)
│   │           │   │   └── unicode-ident feature "default" (*)
│   │           │   ├── syn feature "clone-impls"
│   │           │   │   └── syn v3.0.10 (*)
│   │           │   ├── syn feature "derive"
│   │           │   │   └── syn v3.0.10 (*)
│   │           │   ├── syn feature "parsing"
│   │           │   │   └── syn v3.0.10 (*)
│   │           │   ├── syn feature "printing"
│   │           │   │   └── syn v3.0.10 (*)
│   │           │   └── syn feature "proc-macro"
│   │           │       ├── syn v3.0.10 (*)
│   │           │       ├── proc-macro2 feature "proc-macro" (*)
│   │           │       └── quote feature "proc-macro" (*)
│   │           └── syn feature "full"
│   │               └── syn v3.0.10 (*)
│   ├── clap feature "color"
│   │   ├── clap v4.6.10 (*)
│   │   └── clap_builder feature "color"
│   │       └── clap_builder v4.6.10 (*)
│   ├── clap feature "error-context"
│   │   ├── clap v4.6.10 (*)
│   │   └── clap_builder feature "error-context"
│   │       └── clap_builder v4.6.10 (*)
│   ├── clap feature "help"
│   │   ├── clap v4.6.10 (*)
│   │   └── clap_builder feature "help"
│   │       └── clap_builder v4.6.10 (*)
│   ├── clap feature "std"
│   │   ├── clap v4.6.10 (*)
│   │   └── clap_builder feature "std"
│   │       ├── clap_builder v4.6.10 (*)
│   │       └── anstyle feature "std" (*)
│   ├── clap feature "suggestions"
│   │   ├── clap v4.6.10 (*)
│   │   └── clap_builder feature "suggestions"
│   │       ├── clap_builder v4.6.10 (*)
│   │       └── clap_builder feature "error-context" (*)
│   └── clap feature "usage"
│       ├── clap v4.6.10 (*)
│       └── clap_builder feature "usage"
│           └── clap_builder v4.6.10 (*)
├── clap feature "derive"
│   └── clap v4.6.10 (*)
└── invoicespan-core feature "default"
    └── invoicespan-core v0.0.16 (./core)
        ├── einvoice-validator feature "fetch"
        │   └── einvoice-validator v0.4.0
        │       ├── chacha20poly1305 v0.11.0
        │       │   ├── aead v0.6.1
        │       │   │   ├── crypto-common feature "default"
        │       │   │   │   └── crypto-common v0.2.2
        │       │   │   │       ├── hybrid-array feature "default"
        │       │   │   │       │   └── hybrid-array v0.4.16
        │       │   │   │       │       ├── zeroize v1.9.2
        │       │   │   │       │       ├── subtle feature "const-generics"
        │       │   │   │       │       │   └── subtle v2.6.1
        │       │   │   │       │       ├── typenum feature "const-generics"
        │       │   │   │       │       │   └── typenum v1.20.1
        │       │   │   │       │       └── typenum feature "default"
        │       │   │   │       │           └── typenum v1.20.1
        │       │   │   │       └── rand_core feature "default"
        │       │   │   │           └── rand_core v0.10.1
        │       │   │   └── inout feature "default"
        │       │   │       └── inout v0.2.6
        │       │   │           └── hybrid-array feature "default" (*)
        │       │   ├── cipher feature "default"
        │       │   │   └── cipher v0.5.2
        │       │   │       ├── crypto-common feature "default" (*)
        │       │   │       ├── inout feature "default" (*)
        │       │   │       └── block-buffer feature "default"
        │       │   │           └── block-buffer v0.12.2
        │       │   │               ├── zeroize v1.9.2
        │       │   │               └── hybrid-array feature "default" (*)
        │       │   ├── chacha20 feature "xchacha"
        │       │   │   ├── chacha20 v0.10.2
        │       │   │   │   ├── cipher feature "default" (*)
        │       │   │   │   ├── cipher feature "stream-wrapper"
        │       │   │   │   │   ├── cipher v0.5.2 (*)
        │       │   │   │   │   └── cipher feature "block-buffer"
        │       │   │   │   │       └── cipher v0.5.2 (*)
        │       │   │   │   └── cfg-if feature "default"
        │       │   │   │       └── cfg-if v1.0.5
        │       │   │   └── chacha20 feature "cipher"
        │       │   │       └── chacha20 v0.10.2 (*)
        │       │   └── poly1305 feature "default"
        │       │       └── poly1305 v0.9.1
        │       │           └── universal-hash feature "default"
        │       │               └── universal-hash v0.6.1
        │       │                   ├── crypto-common feature "default" (*)
        │       │                   └── ctutils feature "default"
        │       │                       └── ctutils v0.4.9
        │       │                           ├── subtle v2.6.1
        │       │                           └── cmov feature "default"
        │       │                               └── cmov v0.5.4
        │       ├── getrandom v0.4.4
        │       │   ├── libc v0.2.191
        │       │   └── cfg-if feature "default" (*)
        │       ├── hmac v0.13.0
        │       │   ├── digest feature "default"
        │       │   │   ├── digest v0.11.3
        │       │   │   │   ├── zeroize v1.9.2
        │       │   │   │   ├── crypto-common feature "default" (*)
        │       │   │   │   ├── block-buffer feature "default" (*)
        │       │   │   │   ├── ctutils feature "default" (*)
        │       │   │   │   └── const-oid feature "default"
        │       │   │   │       └── const-oid v0.10.3
        │       │   │   └── digest feature "block-api"
        │       │   │       └── digest v0.11.3 (*)
        │       │   └── digest feature "mac"
        │       │       └── digest v0.11.3 (*)
        │       ├── aes-gcm feature "aes"
        │       │   └── aes-gcm v0.11.1
        │       │       ├── aead v0.6.1 (*)
        │       │       ├── ghash v0.6.0
        │       │       │   ├── polyval feature "default"
        │       │       │   │   └── polyval v0.7.3
        │       │       │   │       ├── cpubits feature "default"
        │       │       │   │       │   └── cpubits v0.1.1
        │       │       │   │       ├── cpufeatures feature "default"
        │       │       │   │       │   └── cpufeatures v0.3.2
        │       │       │   │       │       └── libc v0.2.191
        │       │       │   │       └── universal-hash feature "default" (*)
        │       │       │   └── polyval feature "hazmat"
        │       │       │       └── polyval v0.7.3 (*)
        │       │       ├── aes feature "default"
        │       │       │   └── aes v0.9.4
        │       │       │       ├── cipher feature "default" (*)
        │       │       │       ├── cpubits feature "default" (*)
        │       │       │       └── cpufeatures feature "default" (*)
        │       │       ├── cipher feature "default" (*)
        │       │       ├── ctr feature "default"
        │       │       │   └── ctr v0.10.1
        │       │       │       ├── cipher feature "default" (*)
        │       │       │       └── cipher feature "stream-wrapper" (*)
        │       │       └── ctutils feature "default" (*)
        │       ├── ecdsa feature "der"
        │       │   └── ecdsa v0.17.1
        │       │       ├── zeroize v1.9.2
        │       │       ├── der feature "default"
        │       │       │   └── der v0.8.3
        │       │       │       ├── zeroize v1.9.2
        │       │       │       ├── const-oid feature "default" (*)
        │       │       │       ├── pem-rfc7468 feature "alloc"
        │       │       │       │   ├── pem-rfc7468 v1.0.0
        │       │       │       │   │   └── base64ct feature "default"
        │       │       │       │   │       └── base64ct v1.8.3
        │       │       │       │   └── base64ct feature "alloc"
        │       │       │       │       └── base64ct v1.8.3
        │       │       │       └── pem-rfc7468 feature "default"
        │       │       │           └── pem-rfc7468 v1.0.0 (*)
        │       │       ├── digest feature "oid"
        │       │       │   └── digest v0.11.3 (*)
        │       │       ├── elliptic-curve feature "sec1"
        │       │       │   └── elliptic-curve v0.14.3
        │       │       │       ├── ff v0.14.0
        │       │       │       │   ├── rand_core v0.10.1
        │       │       │       │   └── subtle feature "i128"
        │       │       │       │       └── subtle v2.6.1
        │       │       │       ├── group v0.14.0
        │       │       │       │   ├── ff v0.14.0 (*)
        │       │       │       │   ├── rand_core v0.10.1
        │       │       │       │   └── subtle v2.6.1
        │       │       │       ├── hkdf v0.13.0
        │       │       │       │   └── hmac feature "default"
        │       │       │       │       └── hmac v0.13.0 (*)
        │       │       │       ├── rand_core v0.10.1
        │       │       │       ├── subtle v2.6.1
        │       │       │       ├── zeroize v1.9.2
        │       │       │       ├── crypto-common feature "default" (*)
        │       │       │       ├── crypto-common feature "rand_core"
        │       │       │       │   └── crypto-common v0.2.2 (*)
        │       │       │       ├── hybrid-array feature "zeroize"
        │       │       │       │   └── hybrid-array v0.4.16 (*)
        │       │       │       ├── digest feature "default" (*)
        │       │       │       ├── base16ct feature "default"
        │       │       │       │   └── base16ct v1.0.0
        │       │       │       ├── crypto-bigint feature "hybrid-array"
        │       │       │       │   └── crypto-bigint v0.7.12
        │       │       │       │       ├── num-traits v0.2.19
        │       │       │       │       │   [build-dependencies]
        │       │       │       │       │   └── autocfg feature "default"
        │       │       │       │       │       └── autocfg v1.5.2
        │       │       │       │       ├── rand_core v0.10.1
        │       │       │       │       ├── subtle v2.6.1
        │       │       │       │       ├── zeroize v1.9.2
        │       │       │       │       ├── hybrid-array feature "default" (*)
        │       │       │       │       ├── cpubits feature "default" (*)
        │       │       │       │       └── ctutils feature "default" (*)
        │       │       │       ├── crypto-bigint feature "rand_core"
        │       │       │       │   └── crypto-bigint v0.7.12 (*)
        │       │       │       ├── crypto-bigint feature "subtle"
        │       │       │       │   ├── crypto-bigint v0.7.12 (*)
        │       │       │       │   ├── hybrid-array feature "subtle"
        │       │       │       │   │   └── hybrid-array v0.4.16 (*)
        │       │       │       │   └── ctutils feature "subtle"
        │       │       │       │       └── ctutils v0.4.9 (*)
        │       │       │       ├── crypto-bigint feature "zeroize"
        │       │       │       │   └── crypto-bigint v0.7.12 (*)
        │       │       │       ├── sec1 feature "ctutils"
        │       │       │       │   └── sec1 v0.8.1
        │       │       │       │       ├── base16ct v1.0.0
        │       │       │       │       ├── hybrid-array v0.4.16 (*)
        │       │       │       │       ├── subtle v2.6.1
        │       │       │       │       ├── zeroize v1.9.2
        │       │       │       │       ├── ctutils feature "default" (*)
        │       │       │       │       ├── der feature "default" (*)
        │       │       │       │       └── der feature "oid"
        │       │       │       │           └── der v0.8.3 (*)
        │       │       │       ├── sec1 feature "default"
        │       │       │       │   ├── sec1 v0.8.1 (*)
        │       │       │       │   ├── sec1 feature "der"
        │       │       │       │   │   ├── sec1 v0.8.1 (*)
        │       │       │       │   │   └── sec1 feature "zeroize"
        │       │       │       │   │       ├── sec1 v0.8.1 (*)
        │       │       │       │   │       └── der feature "zeroize"
        │       │       │       │   │           └── der v0.8.3 (*)
        │       │       │       │   └── sec1 feature "point"
        │       │       │       │       └── sec1 v0.8.1 (*)
        │       │       │       ├── sec1 feature "subtle"
        │       │       │       │   └── sec1 v0.8.1 (*)
        │       │       │       └── sec1 feature "zeroize" (*)
        │       │       ├── rfc6979 feature "default"
        │       │       │   └── rfc6979 v0.6.0
        │       │       │       ├── crypto-bigint v0.7.12 (*)
        │       │       │       └── hmac v0.13.0 (*)
        │       │       └── signature feature "rand_core"
        │       │           └── signature v3.0.0
        │       │               ├── digest v0.11.3 (*)
        │       │               └── rand_core v0.10.1
        │       ├── einvoice-schematron feature "default"
        │       │   └── einvoice-schematron v0.4.0
        │       │       ├── einvoice-xml feature "default"
        │       │       │   └── einvoice-xml v0.4.0
        │       │       │       └── memchr feature "default"
        │       │       │           ├── memchr v2.8.4
        │       │       │           └── memchr feature "std"
        │       │       │               ├── memchr v2.8.4
        │       │       │               └── memchr feature "alloc"
        │       │       │                   └── memchr v2.8.4
        │       │       ├── einvoice-xpath feature "default"
        │       │       │   └── einvoice-xpath v0.4.0
        │       │       ├── einvoice-xpath-eval feature "default"
        │       │       │   └── einvoice-xpath-eval v0.4.0
        │       │       │       ├── einvoice-xml feature "default" (*)
        │       │       │       ├── einvoice-xpath feature "default" (*)
        │       │       │       └── einvoice-xdm feature "default"
        │       │       │           └── einvoice-xdm v0.4.0
        │       │       │               ├── regex feature "default"
        │       │       │               │   ├── regex v1.13.2
        │       │       │               │   │   ├── aho-corasick v1.1.5
        │       │       │               │   │   │   └── memchr v2.8.4
        │       │       │               │   │   ├── memchr v2.8.4
        │       │       │               │   │   ├── regex-syntax v0.8.12
        │       │       │               │   │   ├── regex-automata feature "alloc"
        │       │       │               │   │   │   └── regex-automata v0.4.19
        │       │       │               │   │   │       ├── aho-corasick v1.1.5 (*)
        │       │       │               │   │   │       ├── memchr v2.8.4
        │       │       │               │   │   │       └── regex-syntax v0.8.12
        │       │       │               │   │   ├── regex-automata feature "meta"
        │       │       │               │   │   │   ├── regex-automata v0.4.19 (*)
        │       │       │               │   │   │   ├── regex-automata feature "nfa-pikevm"
        │       │       │               │   │   │   │   ├── regex-automata v0.4.19 (*)
        │       │       │               │   │   │   │   └── regex-automata feature "nfa-thompson"
        │       │       │               │   │   │   │       ├── regex-automata v0.4.19 (*)
        │       │       │               │   │   │   │       └── regex-automata feature "alloc" (*)
        │       │       │               │   │   │   └── regex-automata feature "syntax"
        │       │       │               │   │   │       ├── regex-automata v0.4.19 (*)
        │       │       │               │   │   │       └── regex-automata feature "alloc" (*)
        │       │       │               │   │   ├── regex-automata feature "nfa-pikevm" (*)
        │       │       │               │   │   └── regex-automata feature "syntax" (*)
        │       │       │               │   ├── regex-syntax feature "default"
        │       │       │               │   │   ├── regex-syntax v0.8.12
        │       │       │               │   │   ├── regex-syntax feature "std"
        │       │       │               │   │   │   └── regex-syntax v0.8.12
        │       │       │               │   │   └── regex-syntax feature "unicode"
        │       │       │               │   │       ├── regex-syntax v0.8.12
        │       │       │               │   │       ├── regex-syntax feature "unicode-age"
        │       │       │               │   │       │   └── regex-syntax v0.8.12
        │       │       │               │   │       ├── regex-syntax feature "unicode-bool"
        │       │       │               │   │       │   └── regex-syntax v0.8.12
        │       │       │               │   │       ├── regex-syntax feature "unicode-case"
        │       │       │               │   │       │   └── regex-syntax v0.8.12
        │       │       │               │   │       ├── regex-syntax feature "unicode-gencat"
        │       │       │               │   │       │   └── regex-syntax v0.8.12
        │       │       │               │   │       ├── regex-syntax feature "unicode-perl"
        │       │       │               │   │       │   └── regex-syntax v0.8.12
        │       │       │               │   │       ├── regex-syntax feature "unicode-script"
        │       │       │               │   │       │   └── regex-syntax v0.8.12
        │       │       │               │   │       └── regex-syntax feature "unicode-segment"
        │       │       │               │   │           └── regex-syntax v0.8.12
        │       │       │               │   ├── regex feature "perf"
        │       │       │               │   │   ├── regex v1.13.2 (*)
        │       │       │               │   │   ├── regex feature "perf-backtrack"
        │       │       │               │   │   │   ├── regex v1.13.2 (*)
        │       │       │               │   │   │   └── regex-automata feature "nfa-backtrack"
        │       │       │               │   │   │       ├── regex-automata v0.4.19 (*)
        │       │       │               │   │   │       └── regex-automata feature "nfa-thompson" (*)
        │       │       │               │   │   ├── regex feature "perf-cache"
        │       │       │               │   │   │   └── regex v1.13.2 (*)
        │       │       │               │   │   ├── regex feature "perf-dfa"
        │       │       │               │   │   │   ├── regex v1.13.2 (*)
        │       │       │               │   │   │   └── regex-automata feature "hybrid"
        │       │       │               │   │   │       ├── regex-automata v0.4.19 (*)
        │       │       │               │   │   │       ├── regex-automata feature "alloc" (*)
        │       │       │               │   │   │       └── regex-automata feature "nfa-thompson" (*)
        │       │       │               │   │   ├── regex feature "perf-inline"
        │       │       │               │   │   │   ├── regex v1.13.2 (*)
        │       │       │               │   │   │   └── regex-automata feature "perf-inline"
        │       │       │               │   │   │       └── regex-automata v0.4.19 (*)
        │       │       │               │   │   ├── regex feature "perf-literal"
        │       │       │               │   │   │   ├── regex v1.13.2 (*)
        │       │       │               │   │   │   └── regex-automata feature "perf-literal"
        │       │       │               │   │   │       ├── regex-automata v0.4.19 (*)
        │       │       │               │   │   │       ├── regex-automata feature "perf-literal-multisubstring"
        │       │       │               │   │   │       │   └── regex-automata v0.4.19 (*)
        │       │       │               │   │   │       └── regex-automata feature "perf-literal-substring"
        │       │       │               │   │   │           ├── regex-automata v0.4.19 (*)
        │       │       │               │   │   │           └── aho-corasick feature "perf-literal"
        │       │       │               │   │   │               └── aho-corasick v1.1.5 (*)
        │       │       │               │   │   └── regex feature "perf-onepass"
        │       │       │               │   │       ├── regex v1.13.2 (*)
        │       │       │               │   │       └── regex-automata feature "dfa-onepass"
        │       │       │               │   │           ├── regex-automata v0.4.19 (*)
        │       │       │               │   │           └── regex-automata feature "nfa-thompson" (*)
        │       │       │               │   ├── regex feature "std"
        │       │       │               │   │   ├── regex v1.13.2 (*)
        │       │       │               │   │   ├── memchr feature "std" (*)
        │       │       │               │   │   ├── regex-automata feature "std"
        │       │       │               │   │   │   ├── regex-automata v0.4.19 (*)
        │       │       │               │   │   │   ├── memchr feature "std" (*)
        │       │       │               │   │   │   ├── regex-automata feature "alloc" (*)
        │       │       │               │   │   │   ├── aho-corasick feature "std"
        │       │       │               │   │   │   │   ├── aho-corasick v1.1.5 (*)
        │       │       │               │   │   │   │   └── memchr feature "std" (*)
        │       │       │               │   │   │   └── regex-syntax feature "std" (*)
        │       │       │               │   │   ├── aho-corasick feature "std" (*)
        │       │       │               │   │   └── regex-syntax feature "std" (*)
        │       │       │               │   └── regex feature "unicode"
        │       │       │               │       ├── regex v1.13.2 (*)
        │       │       │               │       ├── regex-automata feature "unicode"
        │       │       │               │       │   ├── regex-automata v0.4.19 (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-age"
        │       │       │               │       │   │   ├── regex-automata v0.4.19 (*)
        │       │       │               │       │   │   └── regex-syntax feature "unicode-age" (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-bool"
        │       │       │               │       │   │   ├── regex-automata v0.4.19 (*)
        │       │       │               │       │   │   └── regex-syntax feature "unicode-bool" (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-case"
        │       │       │               │       │   │   ├── regex-automata v0.4.19 (*)
        │       │       │               │       │   │   └── regex-syntax feature "unicode-case" (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-gencat"
        │       │       │               │       │   │   ├── regex-automata v0.4.19 (*)
        │       │       │               │       │   │   └── regex-syntax feature "unicode-gencat" (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-perl"
        │       │       │               │       │   │   ├── regex-automata v0.4.19 (*)
        │       │       │               │       │   │   └── regex-syntax feature "unicode-perl" (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-script"
        │       │       │               │       │   │   ├── regex-automata v0.4.19 (*)
        │       │       │               │       │   │   └── regex-syntax feature "unicode-script" (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-segment"
        │       │       │               │       │   │   ├── regex-automata v0.4.19 (*)
        │       │       │               │       │   │   └── regex-syntax feature "unicode-segment" (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-word-boundary"
        │       │       │               │       │   │   └── regex-automata v0.4.19 (*)
        │       │       │               │       │   └── regex-syntax feature "unicode" (*)
        │       │       │               │       ├── regex-syntax feature "unicode" (*)
        │       │       │               │       ├── regex feature "unicode-age"
        │       │       │               │       │   ├── regex v1.13.2 (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-age" (*)
        │       │       │               │       │   └── regex-syntax feature "unicode-age" (*)
        │       │       │               │       ├── regex feature "unicode-bool"
        │       │       │               │       │   ├── regex v1.13.2 (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-bool" (*)
        │       │       │               │       │   └── regex-syntax feature "unicode-bool" (*)
        │       │       │               │       ├── regex feature "unicode-case"
        │       │       │               │       │   ├── regex v1.13.2 (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-case" (*)
        │       │       │               │       │   └── regex-syntax feature "unicode-case" (*)
        │       │       │               │       ├── regex feature "unicode-gencat"
        │       │       │               │       │   ├── regex v1.13.2 (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-gencat" (*)
        │       │       │               │       │   └── regex-syntax feature "unicode-gencat" (*)
        │       │       │               │       ├── regex feature "unicode-perl"
        │       │       │               │       │   ├── regex v1.13.2 (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-perl" (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-word-boundary" (*)
        │       │       │               │       │   └── regex-syntax feature "unicode-perl" (*)
        │       │       │               │       ├── regex feature "unicode-script"
        │       │       │               │       │   ├── regex v1.13.2 (*)
        │       │       │               │       │   ├── regex-automata feature "unicode-script" (*)
        │       │       │               │       │   └── regex-syntax feature "unicode-script" (*)
        │       │       │               │       └── regex feature "unicode-segment"
        │       │       │               │           ├── regex v1.13.2 (*)
        │       │       │               │           ├── regex-automata feature "unicode-segment" (*)
        │       │       │               │           └── regex-syntax feature "unicode-segment" (*)
        │       │       │               └── einvoice-bigint feature "default"
        │       │       │                   └── einvoice-bigint v0.4.0
        │       │       ├── einvoice-xslt feature "default"
        │       │       │   └── einvoice-xslt v0.4.0
        │       │       │       ├── einvoice-xpath feature "default" (*)
        │       │       │       └── roxmltree feature "default"
        │       │       │           ├── roxmltree v0.21.3
        │       │       │           │   └── memchr v2.8.4
        │       │       │           ├── roxmltree feature "positions"
        │       │       │           │   └── roxmltree v0.21.3 (*)
        │       │       │           └── roxmltree feature "std"
        │       │       │               ├── roxmltree v0.21.3 (*)
        │       │       │               └── memchr feature "std" (*)
        │       │       ├── einvoice-xslt-exec feature "default"
        │       │       │   └── einvoice-xslt-exec v0.4.0
        │       │       │       ├── einvoice-xpath feature "default" (*)
        │       │       │       ├── einvoice-xpath-eval feature "default" (*)
        │       │       │       ├── einvoice-xdm feature "default" (*)
        │       │       │       └── einvoice-xslt feature "default" (*)
        │       │       └── sha2 feature "default"
        │       │           ├── sha2 v0.11.3
        │       │           │   ├── cpufeatures feature "default" (*)
        │       │           │   ├── cfg-if feature "default" (*)
        │       │           │   └── digest feature "default" (*)
        │       │           ├── sha2 feature "alloc"
        │       │           │   ├── sha2 v0.11.3 (*)
        │       │           │   └── digest feature "alloc"
        │       │           │       └── digest v0.11.3 (*)
        │       │           └── sha2 feature "oid"
        │       │               ├── sha2 v0.11.3 (*)
        │       │               └── digest feature "oid" (*)
        │       ├── einvoice-xml feature "default" (*)
        │       ├── einvoice-xpath feature "default" (*)
        │       ├── einvoice-xpath-eval feature "default" (*)
        │       ├── einvoice-xslt feature "default" (*)
        │       ├── einvoice-xslt-exec feature "default" (*)
        │       ├── sha2 feature "default" (*)
        │       ├── einvoice-svrl feature "default"
        │       │   └── einvoice-svrl v0.4.0
        │       │       └── roxmltree feature "default" (*)
        │       ├── einvoice-xsd feature "default"
        │       │   └── einvoice-xsd v0.4.0
        │       │       ├── einvoice-xml feature "default" (*)
        │       │       └── roxmltree feature "default" (*)
        │       ├── miniz_oxide feature "default"
        │       │   ├── miniz_oxide v0.9.1
        │       │   │   └── adler2 v2.0.1
        │       │   └── miniz_oxide feature "with-alloc"
        │       │       └── miniz_oxide v0.9.1 (*)
        │       ├── p256 feature "ecdh"
        │       │   ├── p256 v0.14.0
        │       │   │   ├── sha2 v0.11.3 (*)
        │       │   │   ├── ecdsa feature "der" (*)
        │       │   │   ├── elliptic-curve feature "sec1" (*)
        │       │   │   ├── primefield feature "default"
        │       │   │   │   └── primefield v0.14.0
        │       │   │   │       ├── ff v0.14.0 (*)
        │       │   │   │       ├── rand_core v0.10.1
        │       │   │   │       ├── zeroize v1.9.2
        │       │   │   │       ├── crypto-common feature "default" (*)
        │       │   │   │       ├── crypto-common feature "rand_core" (*)
        │       │   │   │       ├── subtle feature "const-generics" (*)
        │       │   │   │       ├── crypto-bigint feature "hybrid-array" (*)
        │       │   │   │       ├── crypto-bigint feature "rand_core" (*)
        │       │   │   │       └── crypto-bigint feature "subtle" (*)
        │       │   │   └── primeorder feature "default"
        │       │   │       └── primeorder v0.14.0
        │       │   │           ├── wnaf v0.14.1
        │       │   │           │   ├── ff v0.14.0 (*)
        │       │   │           │   ├── group v0.14.0 (*)
        │       │   │           │   ├── primefield v0.14.0 (*)
        │       │   │           │   └── hybrid-array feature "default" (*)
        │       │   │           ├── elliptic-curve feature "arithmetic"
        │       │   │           │   ├── elliptic-curve v0.14.3 (*)
        │       │   │           │   └── elliptic-curve feature "group"
        │       │   │           │       ├── elliptic-curve v0.14.3 (*)
        │       │   │           │       └── elliptic-curve feature "ff"
        │       │   │           │           └── elliptic-curve v0.14.3 (*)
        │       │   │           ├── elliptic-curve feature "sec1" (*)
        │       │   │           └── primefield feature "default" (*)
        │       │   ├── elliptic-curve feature "ecdh"
        │       │   │   ├── elliptic-curve v0.14.3 (*)
        │       │   │   ├── elliptic-curve feature "arithmetic" (*)
        │       │   │   └── elliptic-curve feature "digest"
        │       │   │       └── elliptic-curve v0.14.3 (*)
        │       │   └── p256 feature "arithmetic"
        │       │       ├── p256 v0.14.0 (*)
        │       │       └── elliptic-curve feature "arithmetic" (*)
        │       ├── p256 feature "ecdsa"
        │       │   ├── p256 v0.14.0 (*)
        │       │   ├── ecdsa feature "algorithm"
        │       │   │   ├── ecdsa v0.17.1 (*)
        │       │   │   ├── ecdsa feature "digest"
        │       │   │   │   ├── ecdsa v0.17.1 (*)
        │       │   │   │   ├── elliptic-curve feature "digest" (*)
        │       │   │   │   └── signature feature "digest"
        │       │   │   │       └── signature v3.0.0 (*)
        │       │   │   └── elliptic-curve feature "arithmetic" (*)
        │       │   ├── p256 feature "arithmetic" (*)
        │       │   ├── p256 feature "ecdsa-core"
        │       │   │   └── p256 v0.14.0 (*)
        │       │   └── p256 feature "sha256"
        │       │       ├── p256 v0.14.0 (*)
        │       │       ├── p256 feature "digest"
        │       │       │   ├── p256 v0.14.0 (*)
        │       │       │   ├── ecdsa feature "digest" (*)
        │       │       │   └── p256 feature "ecdsa-core" (*)
        │       │       └── p256 feature "sha2"
        │       │           └── p256 v0.14.0 (*)
        │       ├── p384 feature "ecdh"
        │       │   ├── p384 v0.14.0
        │       │   │   ├── sha2 v0.11.3 (*)
        │       │   │   ├── ecdsa feature "der" (*)
        │       │   │   ├── elliptic-curve feature "sec1" (*)
        │       │   │   ├── primefield feature "default" (*)
        │       │   │   └── primeorder feature "default" (*)
        │       │   ├── elliptic-curve feature "ecdh" (*)
        │       │   └── p384 feature "arithmetic"
        │       │       ├── p384 v0.14.0 (*)
        │       │       ├── elliptic-curve feature "arithmetic" (*)
        │       │       └── elliptic-curve feature "digest" (*)
        │       ├── p384 feature "ecdsa"
        │       │   ├── p384 v0.14.0 (*)
        │       │   ├── ecdsa feature "algorithm" (*)
        │       │   ├── p384 feature "arithmetic" (*)
        │       │   ├── p384 feature "ecdsa-core"
        │       │   │   └── p384 v0.14.0 (*)
        │       │   └── p384 feature "sha384"
        │       │       ├── p384 v0.14.0 (*)
        │       │       ├── p384 feature "digest"
        │       │       │   ├── p384 v0.14.0 (*)
        │       │       │   ├── ecdsa feature "digest" (*)
        │       │       │   └── p384 feature "ecdsa-core" (*)
        │       │       └── p384 feature "sha2"
        │       │           └── p384 v0.14.0 (*)
        │       ├── rsa feature "encoding"
        │       │   └── rsa v0.10.0
        │       │       ├── const-oid v0.10.3
        │       │       ├── crypto-primes v0.7.2
        │       │       │   ├── rand_core v0.10.1
        │       │       │   └── crypto-bigint feature "rand_core" (*)
        │       │       ├── rand_core v0.10.1
        │       │       ├── crypto-common feature "rand_core" (*)
        │       │       ├── zeroize feature "alloc"
        │       │       │   └── zeroize v1.9.2
        │       │       ├── zeroize feature "default"
        │       │       │   ├── zeroize v1.9.2
        │       │       │   └── zeroize feature "alloc" (*)
        │       │       ├── digest feature "alloc" (*)
        │       │       ├── digest feature "oid" (*)
        │       │       ├── crypto-bigint feature "alloc"
        │       │       │   └── crypto-bigint v0.7.12 (*)
        │       │       ├── crypto-bigint feature "zeroize" (*)
        │       │       ├── hmac feature "zeroize"
        │       │       │   ├── hmac v0.13.0 (*)
        │       │       │   └── digest feature "zeroize"
        │       │       │       ├── digest v0.11.3 (*)
        │       │       │       └── block-buffer feature "zeroize"
        │       │       │           └── block-buffer v0.12.2 (*)
        │       │       ├── signature feature "alloc"
        │       │       │   └── signature v3.0.0 (*)
        │       │       ├── signature feature "digest" (*)
        │       │       ├── signature feature "rand_core" (*)
        │       │       ├── sha2 feature "oid" (*)
        │       │       ├── sha2 feature "zeroize"
        │       │       │   ├── sha2 v0.11.3 (*)
        │       │       │   └── digest feature "zeroize" (*)
        │       │       ├── pkcs1 feature "alloc"
        │       │       │   ├── pkcs1 v0.8.0
        │       │       │   │   ├── der feature "default" (*)
        │       │       │   │   ├── der feature "oid" (*)
        │       │       │   │   └── spki feature "default"
        │       │       │   │       └── spki v0.8.1
        │       │       │   │           ├── der feature "default" (*)
        │       │       │   │           └── der feature "oid" (*)
        │       │       │   ├── der feature "alloc"
        │       │       │   │   ├── der v0.8.3 (*)
        │       │       │   │   └── zeroize feature "alloc" (*)
        │       │       │   ├── pkcs1 feature "zeroize"
        │       │       │   │   ├── pkcs1 v0.8.0 (*)
        │       │       │   │   └── der feature "zeroize" (*)
        │       │       │   └── spki feature "alloc"
        │       │       │       ├── spki v0.8.1 (*)
        │       │       │       └── der feature "alloc" (*)
        │       │       ├── pkcs1 feature "pem"
        │       │       │   ├── pkcs1 v0.8.0 (*)
        │       │       │   ├── der feature "pem"
        │       │       │   │   ├── der v0.8.3 (*)
        │       │       │   │   ├── der feature "alloc" (*)
        │       │       │   │   └── der feature "zeroize" (*)
        │       │       │   └── pkcs1 feature "alloc" (*)
        │       │       ├── spki feature "alloc" (*)
        │       │       ├── pkcs8 feature "alloc"
        │       │       │   ├── pkcs8 v0.11.0
        │       │       │   │   ├── der feature "default" (*)
        │       │       │   │   ├── der feature "oid" (*)
        │       │       │   │   └── spki feature "default" (*)
        │       │       │   ├── der feature "alloc" (*)
        │       │       │   ├── der feature "zeroize" (*)
        │       │       │   └── spki feature "alloc" (*)
        │       │       └── pkcs8 feature "pem"
        │       │           ├── pkcs8 v0.11.0 (*)
        │       │           ├── der feature "pem" (*)
        │       │           ├── spki feature "pem"
        │       │           │   ├── spki v0.8.1 (*)
        │       │           │   ├── der feature "pem" (*)
        │       │           │   └── spki feature "alloc" (*)
        │       │           └── pkcs8 feature "alloc" (*)
        │       ├── rsa feature "pkcs1v15"
        │       │   └── rsa v0.10.0 (*)
        │       ├── rsa feature "std"
        │       │   ├── rsa v0.10.0 (*)
        │       │   ├── pkcs1 feature "std"
        │       │   │   ├── pkcs1 v0.8.0 (*)
        │       │   │   ├── der feature "std"
        │       │   │   │   ├── der v0.8.3 (*)
        │       │   │   │   └── der feature "alloc" (*)
        │       │   │   └── pkcs1 feature "alloc" (*)
        │       │   └── pkcs8 feature "std"
        │       │       ├── pkcs8 v0.11.0 (*)
        │       │       ├── der feature "std" (*)
        │       │       ├── spki feature "std"
        │       │       │   ├── spki v0.8.1 (*)
        │       │       │   ├── der feature "std" (*)
        │       │       │   └── spki feature "alloc" (*)
        │       │       └── pkcs8 feature "alloc" (*)
        │       ├── rustls feature "custom-provider"
        │       │   └── rustls v0.23.49
        │       │       ├── subtle v2.6.1
        │       │       ├── zeroize feature "default" (*)
        │       │       ├── once_cell feature "alloc"
        │       │       │   ├── once_cell v1.21.4
        │       │       │   └── once_cell feature "race"
        │       │       │       └── once_cell v1.21.4
        │       │       ├── once_cell feature "race" (*)
        │       │       ├── rustls-pki-types feature "alloc"
        │       │       │   └── rustls-pki-types v1.16.0
        │       │       │       └── zeroize feature "default" (*)
        │       │       ├── rustls-pki-types feature "default"
        │       │       │   ├── rustls-pki-types v1.16.0 (*)
        │       │       │   └── rustls-pki-types feature "alloc" (*)
        │       │       └── rustls-webpki feature "alloc"
        │       │           ├── rustls-webpki v0.103.17
        │       │           │   ├── rustls-pki-types v1.16.0 (*)
        │       │           │   └── untrusted feature "default"
        │       │           │       └── untrusted v0.9.0
        │       │           └── rustls-pki-types feature "alloc" (*)
        │       ├── rustls feature "std"
        │       │   ├── rustls v0.23.49 (*)
        │       │   ├── once_cell feature "std"
        │       │   │   ├── once_cell v1.21.4
        │       │   │   └── once_cell feature "alloc" (*)
        │       │   ├── rustls-pki-types feature "std"
        │       │   │   ├── rustls-pki-types v1.16.0 (*)
        │       │   │   └── rustls-pki-types feature "alloc" (*)
        │       │   └── rustls-webpki feature "std"
        │       │       ├── rustls-webpki v0.103.17 (*)
        │       │       ├── rustls-pki-types feature "std" (*)
        │       │       └── rustls-webpki feature "alloc" (*)
        │       ├── rustls feature "tls12"
        │       │   └── rustls v0.23.49 (*)
        │       └── webpki-roots feature "default"
        │           └── webpki-roots v1.0.12
        │               └── rustls-pki-types v1.16.0 (*)
        ├── roxmltree feature "default" (*)
        ├── invoicespan-rules feature "default"
        │   └── invoicespan-rules v0.0.16 (./rules-pack)
        │       ├── serde feature "default"
        │       │   ├── serde v1.0.230
        │       │   │   ├── serde_core feature "result"
        │       │   │   │   └── serde_core v1.0.230
        │       │   │   └── serde_derive feature "default"
        │       │   │       └── serde_derive v1.0.230 (proc-macro)
        │       │   │           ├── proc-macro2 feature "proc-macro" (*)
        │       │   │           ├── quote feature "proc-macro" (*)
        │       │   │           ├── syn feature "clone-impls" (*)
        │       │   │           ├── syn feature "derive" (*)
        │       │   │           ├── syn feature "parsing" (*)
        │       │   │           ├── syn feature "printing" (*)
        │       │   │           └── syn feature "proc-macro" (*)
        │       │   └── serde feature "std"
        │       │       ├── serde v1.0.230 (*)
        │       │       └── serde_core feature "std"
        │       │           └── serde_core v1.0.230
        │       ├── serde feature "derive"
        │       │   ├── serde v1.0.230 (*)
        │       │   └── serde feature "serde_derive"
        │       │       └── serde v1.0.230 (*)
        │       └── toml feature "default"
        │           ├── toml v1.2.3+spec-1.1.0
        │           │   ├── winnow v1.0.5
        │           │   ├── serde_core feature "alloc"
        │           │   │   └── serde_core v1.0.230
        │           │   ├── serde_spanned feature "alloc"
        │           │   │   ├── serde_spanned v1.1.3
        │           │   │   │   └── serde_core v1.0.230
        │           │   │   └── serde_core feature "alloc" (*)
        │           │   ├── toml_datetime feature "alloc"
        │           │   │   ├── toml_datetime v1.1.3+spec-1.1.0
        │           │   │   │   └── serde_core v1.0.230
        │           │   │   └── serde_core feature "alloc" (*)
        │           │   ├── toml_parser feature "alloc"
        │           │   │   └── toml_parser v1.1.7+spec-1.1.0
        │           │   │       └── winnow v1.0.5
        │           │   └── toml_writer feature "alloc"
        │           │       └── toml_writer v1.2.0+spec-1.1.0
        │           ├── toml feature "display"
        │           │   └── toml v1.2.3+spec-1.1.0 (*)
        │           ├── toml feature "parse"
        │           │   └── toml v1.2.3+spec-1.1.0 (*)
        │           ├── toml feature "serde"
        │           │   ├── toml v1.2.3+spec-1.1.0 (*)
        │           │   ├── serde_spanned feature "serde"
        │           │   │   └── serde_spanned v1.1.3 (*)
        │           │   └── toml_datetime feature "serde"
        │           │       └── toml_datetime v1.1.3+spec-1.1.0 (*)
        │           └── toml feature "std"
        │               ├── toml v1.2.3+spec-1.1.0 (*)
        │               ├── serde_core feature "std" (*)
        │               ├── serde_spanned feature "std"
        │               │   ├── serde_spanned v1.1.3 (*)
        │               │   ├── serde_core feature "std" (*)
        │               │   └── serde_spanned feature "alloc" (*)
        │               ├── toml_datetime feature "std"
        │               │   ├── toml_datetime v1.1.3+spec-1.1.0 (*)
        │               │   ├── serde_core feature "std" (*)
        │               │   └── toml_datetime feature "alloc" (*)
        │               ├── toml_parser feature "std"
        │               │   ├── toml_parser v1.1.7+spec-1.1.0 (*)
        │               │   └── toml_parser feature "alloc" (*)
        │               └── toml_writer feature "std"
        │                   ├── toml_writer v1.2.0+spec-1.1.0
        │                   └── toml_writer feature "alloc" (*)
        ├── serde feature "default" (*)
        ├── serde feature "derive" (*)
        ├── serde_json feature "default"
        │   ├── serde_json v1.0.157
        │   │   ├── memchr v2.8.4
        │   │   ├── serde_core v1.0.230
        │   │   ├── itoa feature "default"
        │   │   │   └── itoa v1.0.19
        │   │   └── zmij feature "default"
        │   │       └── zmij v1.0.23
        │   └── serde_json feature "std"
        │       ├── serde_json v1.0.157 (*)
        │       ├── memchr feature "std" (*)
        │       └── serde_core feature "std" (*)
        └── thiserror feature "default"
            ├── thiserror v2.0.21
            │   └── thiserror-impl feature "default"
            │       └── thiserror-impl v2.0.21 (proc-macro)
            │           ├── proc-macro2 feature "default" (*)
            │           ├── quote feature "default" (*)
            │           └── syn feature "default" (*)
            └── thiserror feature "std"
                └── thiserror v2.0.21 (*)
[dev-dependencies]
├── assert_cmd feature "default"
│   └── assert_cmd v2.2.2
│       ├── anstyle feature "default" (*)
│       ├── bstr feature "default"
│       │   ├── bstr v1.14.0
│       │   │   ├── memchr v2.8.4
│       │   │   └── regex-automata feature "dfa-search"
│       │   │       └── regex-automata v0.4.19 (*)
│       │   ├── bstr feature "std"
│       │   │   ├── bstr v1.14.0 (*)
│       │   │   ├── bstr feature "alloc"
│       │   │   │   ├── bstr v1.14.0 (*)
│       │   │   │   └── memchr feature "alloc" (*)
│       │   │   └── memchr feature "std" (*)
│       │   └── bstr feature "unicode"
│       │       └── bstr v1.14.0 (*)
│       ├── predicates feature "diff"
│       │   └── predicates v3.1.4
│       │       ├── anstyle feature "default" (*)
│       │       ├── difflib feature "default"
│       │       │   └── difflib v0.4.0
│       │       ├── float-cmp feature "default"
│       │       │   ├── float-cmp v0.10.0
│       │       │   │   └── num-traits v0.2.19 (*)
│       │       │   └── float-cmp feature "ratio"
│       │       │       ├── float-cmp v0.10.0 (*)
│       │       │       └── float-cmp feature "num-traits"
│       │       │           └── float-cmp v0.10.0 (*)
│       │       ├── normalize-line-endings feature "default"
│       │       │   └── normalize-line-endings v0.3.0
│       │       ├── predicates-core feature "default"
│       │       │   └── predicates-core v1.0.10
│       │       └── regex feature "default" (*)
│       ├── predicates-core feature "default" (*)
│       ├── predicates-tree feature "default"
│       │   └── predicates-tree v1.0.13
│       │       ├── predicates-core feature "default" (*)
│       │       └── termtree feature "default"
│       │           └── termtree v0.5.1
│       └── wait-timeout feature "default"
│           └── wait-timeout v0.2.1
│               └── libc feature "default"
│                   ├── libc v0.2.191
│                   └── libc feature "std"
│                       └── libc v0.2.191
├── predicates feature "default"
│   ├── predicates v3.1.4 (*)
│   ├── predicates feature "color"
│   │   └── predicates v3.1.4 (*)
│   ├── predicates feature "diff" (*)
│   ├── predicates feature "float-cmp"
│   │   └── predicates v3.1.4 (*)
│   ├── predicates feature "normalize-line-endings"
│   │   └── predicates v3.1.4 (*)
│   └── predicates feature "regex"
│       └── predicates v3.1.4 (*)
└── tempfile feature "default"
    ├── tempfile v3.27.0
    │   ├── getrandom v0.4.4 (*)
    │   ├── once_cell feature "std" (*)
    │   ├── fastrand feature "default"
    │   │   ├── fastrand v2.5.0
    │   │   └── fastrand feature "std"
    │   │       ├── fastrand v2.5.0
    │   │       └── fastrand feature "alloc"
    │   │           └── fastrand v2.5.0
    │   ├── rustix feature "default"
    │   │   ├── rustix v1.1.6
    │   │   │   ├── bitflags v2.13.2
    │   │   │   ├── errno v0.3.15
    │   │   │   │   └── libc v0.2.191
    │   │   │   └── libc v0.2.191
    │   │   └── rustix feature "std"
    │   │       ├── rustix v1.1.6 (*)
    │   │       ├── libc feature "std" (*)
    │   │       ├── rustix feature "alloc"
    │   │       │   └── rustix v1.1.6 (*)
    │   │       ├── bitflags feature "std"
    │   │       │   └── bitflags v2.13.2
    │   │       └── errno feature "std"
    │   │           ├── errno v0.3.15 (*)
    │   │           └── libc feature "std" (*)
    │   └── rustix feature "fs"
    │       └── rustix v1.1.6 (*)
    └── tempfile feature "getrandom"
        └── tempfile v3.27.0 (*)
```

</details>

## P0-02 · 0.0.18 · 15 December 2026

`development` aur annotated tag `0.0.17` GitHub par `ae96fcf` se mile. Is unit mein Peppol 3.0.22 UBL Invoice ke liye `check`, `rules fetch` aur `rules list` bane. Engine 0.4.0 ka sirf `fetch` feature hai. Teen qism ke profiles, D1–D5, schema aur dono stylesheets ka record, verdicts, exit 0–5, masked text aur JSON v0 shamil hain. CLI invoice ko disk par save nahin karti. Rules cache mein sirf rules aate hain.

### Jaanch ka khulasa

Yeh commit se pehle ka local record hai. Push ke baad [GitHub ke isi version ke checks](https://github.com/hafizahmedzia/invoicespan/commits/0.0.18/) mein `checks`, `fetch-smoke` aur `conformance` dekhein. Official files repo se bahar rahin. `conformance` job pehle CLI se pack leta hai aur phir pinned commit `38d693d71d28d813781323a6ca97324edcc4d239` ke official tests alag folder mein kholta hai.

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`, version check aur gitleaks pass. Koi nayi dependency nahin. Lock mein sirf apne teen packages ka version badla.
- Rust ke 19 tests mein se aam run mein 16 chale aur pass hue. 3 ko verified pack ya official files chahiye thin. Unhi inputs ke saath `cargo test --workspace -- --include-ignored` mein 19/19 pass, 0 chhore. Naye adapter ka fetch-smoke bhi pass hua.
- Alag se network band karke 57 CLI cases pass hue. 29 poori JSON files se milaan hua. Version aur machine ke cache ka raasta milane ke baad un dono badalne wali values ko golden mein normalize kiya hai. Summary alag se documents ki ginti se milayi.
- Neeche ginti [roadmap](../roadmap/phase-00-roadmap.md#tests) ke maqsad ke hisaab se hai. Ek hi case maslan naam chhupane aur exit code dono ka saboot de sakta hai. Rows ko aapas mein jama na karein.

| Test | Kul | Chale | Pass | Chhore aur wajah |
| --- | ---: | ---: | ---: | --- |
| 1 · Official cases | 678 | 581 | 581 | 97, jin mein 93 CreditNote aur 4 Order hain. P0 sirf Invoice hai. |
| 1 · Runner ke do nakami tests | 2 | 2 | 2 | 0 |
| 2 · Poori file aur adapter | 10 | 10 | 10 | 0 |
| 3 · Run aur document ki tarteeb | 57 | 57 | 57 | 0 |
| 4 · JSON aur khaali stdout | 33 | 33 | 33 | 0 |
| 5 · Rules aur fetch | 27 | 27 | 27 | 0 |
| 6a · Masking | 10 | 10 | 10 | 0 |

**Test 1** — [Runner](../../core/tests/conformance.rs) ne 590 mein se 590 tawaqquaat poori ki. Ghalat pass 0, ghalat reject 0, ghalat darja 0, adhoore 0, be-nateeja 0. Ek R001 success case mein Peppol ki report hatane aur ek warning ko fatal karne par runner ne dono nakamiyan pakrin. Asal engine report se stylesheet hatane par bhi adapter ne `NOT_RUN` diya. Khaali set aur be-wajah chhore case ke khilaf bhi test hai.

**Test 2** — 5 farzi invoices se PASS, warning-only PASS, fatal FAIL, sirf XSD ka FAIL aur XSD ke saath stylesheet failure par D7 mila. Alag 3 D6 cases mein Internal, NotXml aur depth aaye. Ek finding ki ID nahin thi aur khaali location `null` bani. Aakhri R001 mein rule ki tawaqqo poori hui magar poori file FAIL thi. Mukammal reports par engine ke verdict se bhi milaan hua.

**Test 3** — [CLI script](../../scripts/p0_contracts.py) mein 4 R1, 9 R2–R6, 18 input, 6 file, 6 folder aur profile, 2 batch, 1 beech mein mitne wali file aur 5 poori invoices. [Adapter](../../core/src/engine/einvoice.rs) mein 6 aur cases, jin mein version mismatch, D6 aur D7 shamil hain. Dono tarteebon mein kharab XML, PASS aur CreditNote ka exit 4 aur summary ek jaisi thi. `--show-values` anjaana flag hai aur R1 par 2 deta hai.

**Test 4** — [29 golden files](../../cli/tests/golden) aur R1 ke 4 khaali stdout cases. D6 par khaali checks, D7 par `FAILED` ya `NOT_RUN`, aur mukammal run par `RAN`. Missing, invalid, ready aur cache folder tay na hone ke chaar list cases hain. P0-03 ke R4, unmasked aur panic cases is ginti se bahar hain.

**Test 5** — [10 offline fetch cases](../../scripts/p0_fetch.py), [7 interruptions](../../scripts/p0_interrupt.py), [1 network case](../../scripts/p0_network.py), 4 list, 2 fetch profile aur 3 check failures (missing, corrupt, mismatch). Do fetch saath chale aur dono ka exit 0 tha. [Download calls ki alag ginti](../../scripts/p0_download_counts.py) mein kharab local archive, kharab local skeleton aur sirf archive network se laane par 0, 0 aur 1 calls milin. Yeh ginti usi teen cases ki doosri jaanch hai. LLDB se process rokne aur download ginne wale tests macOS par chale. GitHub ka Linux job official cases aur offline CLI contracts chalata hai.

**Test 6a** — [3 masking tests](../../core/src/mask.rs), ek poora masked finding golden aur 6 file cases. Lambi values, 1–2 harf ke poore lafz, do spaces, newline, normalize ki hui shakal, XSD aur hassas file naam jaanche. Naam, code ya path ki jagah file ka number diya. Valid, kharab, ghayab aur bari file ka raasta text, JSON ya stderr mein nahin mila. Stdin ka label `<stdin>` hai.

### Break-It · 17/17 pass

| # | Case | Asal nateeja |
| ---: | --- | --- |
| 1 | 20 MiB aur ek byte zyada | File aur stdin dono mein 20,971,520 bytes par PASS 0, agli byte par `TOO_LARGE` 2 |
| 2 | UTF-8 BOM | PASS 0 |
| 3 | UTF-16, ISO-8859-1 declaration, ghalat bytes | Teeno `UNSUPPORTED_ENCODING` 2 |
| 4 | DOCTYPE, XXE, entity expansion | Teeno D3 par `DOCTYPE_NOT_ALLOWED` 2, parser se pehle inkaar |
| 5 | Depth 256, 257, 300 | 256 par engine tak gaya aur farzi structure ka FAIL 1, baqi dono `TOO_DEEP` 2 |
| 6 | Folder ke symlinks aur loop | Dono chhore, andar ke folders bhi chhore, XML naam bytes ki tarteeb mein |
| 7 | Seedha diya symlink | File parhi, PASS 0 |
| 8 | Run ke dauran file miti | Pehla stdin PASS, doosri `READ_FAILED` 2, teesri PASS |
| 9 | Khaali folder akela aur file ke saath | `EMPTY_INPUT` 2, saath wali file ka PASS bhi mila |
| 10 | Folder ki ijazat nahin | Folder ki entry `READ_FAILED` 2 |
| 11 | Do dafa stdin | R5 `BAD_ARGUMENT` 2, khaali cache se pehle |
| 12 | CreditNote, CII, ghalat namespace, anjaana root | Chaaron `NOT_SUPPORTED` 4 |
| 13 | Unsupported aur anjaane profiles | Peppol 3.1.0 aur XRechnung par 4, xyz aur ghayab profile par 2 |
| 14 | Kharab cache, hash aur version | `RULES_CORRUPT` ya `RULES_MISMATCH` 5, check ne marammat nahin ki |
| 15 | Ghalat local hash | `FETCH_FAILED` 5, kharab file ke liye koi download nahin |
| 16 | Renames ke beech process roka | 5 pehle ke maqamat par INVALID, dono renames ke beech MISSING, doosre rename ke baad READY. Dobara fetch 7/7 READY |
| 17 | Hassas naam aur kharab XML | `NOT_XML` 2, sirf `#1`, naam kahin nahin |

### Baaqi kaam

P0-02 ke liye owner ka koi naya faisla baqi nahin. Engine aur is unit ke contract mein koi aisa farq nahin mila jo kaam roke. P0-03 shuru nahin ki. Wazahat aur BT map baad ke units mein hain. OpenPeppol ka jawab aane tak bahari pilot ruka rahega.

## P0-03 · 0.0.19 · 15 December 2026

`development` aur annotated tag `0.0.18` GitHub par `c6aabff` se mile. [ADR-005 F-01](../decisions/ADR-005-p0-owner-faisle.md) ke mutabiq `ispan check --show-values` sirf tab asal values aur file ka raasta dikha sakta hai jab stdout aur stderr dono terminal hon aur `CI` maujood na ho. Flag ke baghair masking hamesha on hai. [CLI](../../cli/src/commands/check.rs) ijazat dekhti hai aur [core](../../core/src/profile.rs) R4 ko R2–R3 ke baad aur R5–R6 se pehle lagata hai. Library seedhi istemal karne wale ko apni ijazat khud tay karni hai.

### Local nateeje

| Test | Kul | Chale | Pass | Chhore | Kya jaancha |
| --- | ---: | ---: | ---: | ---: | --- |
| 3 · R4 ki tarteeb | 8 | 8 | 8 | 0 | R1, R2 ki do shaklein, R3, R4 ke saath do stdin ya ghayab pack, ijazat ke baad R5 aur R6 |
| 4 · JSON aur panic | 5 | 5 | 5 | 0 | Teen golden files aur do panic cases mein stdout ke 0 bytes |
| 6b · Privacy | 68 | 68 | 68 | 0 | 36 stream cases, 3 mazeed CI values, 8 tarteeb, 8 value checks, 11 file aur folder, 2 panic |
| 6b · Disk ka milaan | 68 | 68 | 68 | 0 | Usi 68 runs mein har baar pehle aur baad ka milaan |
| 6b · Disk guard ki apni jaanch | 2 | 2 | 2 | 0 | Temp aur cache mein farzi file daalne par dono tabdeeliyan pakri gayin |
| 7 · Child process mein panic | 2 | 2 | 2 | 0 | Text aur JSON, dono mein exit 3 aur stderr ki aik line |

Rows ek doosre se milti hain. Yahan 68 alag CLI runs hain. [Privacy script](../../scripts/p0_privacy.py) ne Python standard library ki PTY se dono terminal streams alag banayin. File ke liye regular file aur pipe ke liye pipe istemal hua. Koi naya package ya permission ka faisla darkaar nahin tha.

### Har stream ka nateeja

Neeche har cell text aur JSON dono mein jaancha. `0` ka matlab hai is durust farzi invoice par ijazat, PASS aur `masked: false`. Ghalat invoice ko ijazat ke bawajood us ka apna verdict milta hai. `R4 / 2` ka matlab hai `SHOW_VALUES_NOT_ALLOWED`, exit 2, `masked: true`, khaali documents aur koi pack load nahin hua. JSON stdout par tha aur stderr khaali tha. Text mein rukawat sirf stderr par aayi.

| stdout | stderr | CI ghayab | CI set |
| --- | --- | --- | --- |
| Terminal | Terminal | 0 | R4 / 2 |
| Terminal | Pipe | R4 / 2 | R4 / 2 |
| Terminal | File | R4 / 2 | R4 / 2 |
| Pipe | Terminal | R4 / 2 | R4 / 2 |
| Pipe | Pipe | R4 / 2 | R4 / 2 |
| Pipe | File | R4 / 2 | R4 / 2 |
| File | Terminal | R4 / 2 | R4 / 2 |
| File | Pipe | R4 / 2 | R4 / 2 |
| File | File | R4 / 2 | R4 / 2 |

`CI=true` ke ilawa dono terminals ke saath `CI=""`, `CI=false` aur `CI=0` par bhi JSON mein R4 aur exit 2 mile. Flag ke baghair dono terminals par bhi [masked](../../cli/tests/golden/values-masked.json) output mila. Ijazat ke saath usi farzi invoice ka [unmasked](../../cli/tests/golden/values-shown.json) output aur rok par [R4](../../cli/tests/golden/r4.json) ka poora JSON mila. Sirf tool version normalize kiya.

### Privacy, panic aur disk

- Lambi, ek aur do harf ki values, lafz ke andar ke harf, do spaces aur newline ke baad normalize hui value aur XSD ki ghalti jaanchi. Ghayab, kharab, 20 MiB se bari aur durust file ke hassas naam text, JSON aur stderr mein masked rahe. Folder se mili file bhi jaanchi.
- [Panic test](../../cli/tests/panic.rs) sirf alag test executable mein chalta hai. Report tayyar hone par jaan boojh kar panic karwaya. [Hook aur catch_unwind](../../cli/src/guard.rs) ne `RUST_BACKTRACE=full` ke bawajood sirf `internal error in ispan 0.0.19; please report` aur ek newline di. Payload, jagah, backtrace aur adhoora JSON kahin nahin aaye.
- Faisla yeh tha ke command ka output pehle memory mein tayyar ho aur kamyab wapsi par likha jaye. Seedha likhne se panic se pehle bheja hua matn wapas nahin liya ja sakta. Is liye fetch ka progress paigham bhi command ke aakhir mein stderr par milta hai. Agar live progress chahiye to panic ke waqt sirf ek line wala qaida pehle dekhna hoga.
- [Clippy](../../clippy.toml) ke 6 mana tareeqe aur dono packages mein lint ki pabandi check ki. Har process ke liye alag test mahaul mein temp, home, working directory, XDG aur rules cache ke file naam, inode, size, tabdeeli ka waqt aur SHA-256 milaye. Yeh un jagahon ki jaanch hai. OS ka zabardasti process band karna ya har mumkin disk operation trace karna is test ka daawa nahin.
- [CI](../../.github/workflows/ci.yml) mein `privacy` apna verified pack temporary folder mein leta hai. Asal checks network band karke kam ikhtiyarat ke saath chalte hain. Koi OpenPeppol file commit nahin hui.

### Quality gates aur baqi kaam

`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`, versions aur gitleaks local pass. Aam Rust run mein 19 mein se 16 tests pass hue. 3 ko official files ya verified cache chahiye the. Dono muhayya karke poore run mein 19/19 pass hue. Panic ke do child cases alag executable mein hain. Pichhle unit ke 57/57 CLI cases aur 581 Invoice cases ki 590/590 tawaqquaat bhi sahi thin. Pehle ki tarah 93 CreditNote aur 4 Order P0 se bahar hain.

Push ke baad [GitHub par 0.0.19 ki jaanch](https://github.com/hafizahmedzia/invoicespan/commits/0.0.19/) mein chaar jobs dekhni hain. P0-03 ke liye owner ka koi faisla baqi nahin. P0-04 shuru nahin ki. Bahari pilot OpenPeppol ke jawab tak ruka hai.
