# Third-party notices — Windows x64

This notice covers the Rust normal dependency graphs for Nobody Mod Manager and the Tauri launcher, locked to the Cargo.lock files inspected for this candidate. The table conservatively includes procedural macros and their normal dependencies, which may be build-host-only. `both` means present in both graphs; `Tauri` and `Win32` identify the corresponding launcher. Distribute this file alongside the complete `third-party/` directory; the license and NOTICE files there retain upstream copyright and attribution. License expressions preserve upstream Cargo metadata; `OR` offers a choice, while `AND` requires all named terms. Slash expressions are preserved as published.

These notices are based on the Windows x64 dependency graph. The license files linked below are in the release ZIP. The inventory excludes build-only and development dependencies.

## Runtime dependencies

| Package | Declared license | Graph | Included upstream license and notice files |
| --- | --- | --- | --- |
| [adler2 2.0.1](https://github.com/oyvindln/adler2) | 0BSD OR MIT OR Apache-2.0 | both | [LICENSE-0BSD](third-party/adler2-2.0.1/LICENSE-0BSD), [LICENSE-APACHE](third-party/adler2-2.0.1/LICENSE-APACHE), [LICENSE-MIT](third-party/adler2-2.0.1/LICENSE-MIT) |
| [aes 0.9.4](https://github.com/RustCrypto/block-ciphers) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/aes-0.9.4/LICENSE-APACHE), [LICENSE-MIT](third-party/aes-0.9.4/LICENSE-MIT) |
| [aho-corasick 1.1.5](https://github.com/BurntSushi/aho-corasick) | Unlicense OR MIT | Tauri | [COPYING](third-party/aho-corasick-1.1.5/COPYING), [LICENSE-MIT](third-party/aho-corasick-1.1.5/LICENSE-MIT) |
| [aliasable 0.1.3](https://github.com/avitex/rust-aliasable) | MIT | both | [LICENSE](third-party/aliasable-0.1.3/LICENSE) |
| [alloc-no-stdlib 3.0.0](https://github.com/dropbox/rust-alloc-no-stdlib) | BSD-3-Clause | Tauri | [LICENSE](third-party/alloc-no-stdlib-3.0.0/LICENSE) |
| [alloc-stdlib 0.3.0](https://github.com/dropbox/rust-alloc-no-stdlib) | BSD-3-Clause | Tauri | [LICENSE](third-party/alloc-stdlib-0.3.0/LICENSE) |
| [analyssa 0.7.1](https://github.com/ATRAPSLLC/analyssa) | Apache-2.0 | both | [LICENSE](third-party/analyssa-0.7.1/LICENSE), [NOTICE](third-party/analyssa-0.7.1/NOTICE) |
| [anyhow 1.0.105](https://github.com/dtolnay/anyhow) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/anyhow-1.0.105/LICENSE-APACHE), [LICENSE-MIT](third-party/anyhow-1.0.105/LICENSE-MIT) |
| [base64 0.23.1](https://github.com/marshallpierce/rust-base64) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/base64-0.23.1/LICENSE-APACHE), [LICENSE-MIT](third-party/base64-0.23.1/LICENSE-MIT) |
| [bit-set 0.11.1](https://github.com/contain-rs/bit-vec) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE](third-party/bit-set-0.11.1/LICENSE-APACHE), [LICENSE-MIT](third-party/bit-set-0.11.1/LICENSE-MIT) |
| [bit-vec 0.10.2](https://github.com/contain-rs/bit-vec) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE](third-party/bit-vec-0.10.2/LICENSE-APACHE), [LICENSE-MIT](third-party/bit-vec-0.10.2/LICENSE-MIT) |
| [bitflags 2.13.2](https://github.com/bitflags/bitflags) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/bitflags-2.13.2/LICENSE-APACHE), [LICENSE-MIT](third-party/bitflags-2.13.2/LICENSE-MIT) |
| [block-buffer 0.10.4](https://github.com/RustCrypto/utils) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/block-buffer-0.10.4/LICENSE-APACHE), [LICENSE-MIT](third-party/block-buffer-0.10.4/LICENSE-MIT) |
| [block-buffer 0.12.1](https://github.com/RustCrypto/utils) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/block-buffer-0.12.1/LICENSE-APACHE), [LICENSE-MIT](third-party/block-buffer-0.12.1/LICENSE-MIT) |
| [block-padding 0.4.2](https://github.com/RustCrypto/utils) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/block-padding-0.4.2/LICENSE-APACHE), [LICENSE-MIT](third-party/block-padding-0.4.2/LICENSE-MIT) |
| [boxcar 0.2.14](https://github.com/ibraheemdev/boxcar) | MIT | both | [LICENSE](third-party/boxcar-0.2.14/LICENSE) |
| [brotli 9.1.5](https://github.com/dropbox/rust-brotli) | BSD-3-Clause AND MIT | Tauri | [LICENSE.BSD-3-Clause](third-party/brotli-9.1.5/LICENSE.BSD-3-Clause), [LICENSE.MIT](third-party/brotli-9.1.5/LICENSE.MIT) |
| [brotli-decompressor 6.4.2](https://github.com/dropbox/rust-brotli-decompressor) | BSD-3-Clause/MIT | Tauri | [LICENSE](third-party/brotli-decompressor-6.4.2/LICENSE) |
| [bumpalo 3.20.4](https://github.com/fitzgen/bumpalo) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/bumpalo-3.20.4/LICENSE-APACHE), [LICENSE-MIT](third-party/bumpalo-3.20.4/LICENSE-MIT) |
| [byteorder 1.5.1](https://github.com/BurntSushi/byteorder) | Unlicense OR MIT | both | [COPYING](third-party/byteorder-1.5.1/COPYING), [LICENSE-MIT](third-party/byteorder-1.5.1/LICENSE-MIT) |
| [bytes 1.12.2](https://github.com/tokio-rs/bytes) | MIT | Tauri | [LICENSE](third-party/bytes-1.12.2/LICENSE) |
| [camino 1.2.6](https://github.com/camino-rs/camino) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/camino-1.2.6/LICENSE-APACHE), [LICENSE-MIT](third-party/camino-1.2.6/LICENSE-MIT) |
| [cargo-platform 0.3.3](https://github.com/rust-lang/cargo) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/cargo-platform-0.3.3/LICENSE-APACHE), [LICENSE-MIT](third-party/cargo-platform-0.3.3/LICENSE-MIT) |
| [cargo_metadata 0.23.1](https://github.com/oli-obk/cargo_metadata) | MIT | Tauri | [LICENSE-MIT](third-party/cargo_metadata-0.23.1/LICENSE-MIT) |
| [cbc 0.2.1](https://github.com/RustCrypto/block-modes) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/cbc-0.2.1/LICENSE-APACHE), [LICENSE-MIT](third-party/cbc-0.2.1/LICENSE-MIT) |
| [cfb 0.14.0](https://github.com/mdsteele/rust-cfb) | MIT | Tauri | [LICENSE](third-party/cfb-0.14.0/LICENSE) |
| [cfg-if 1.0.5](https://github.com/rust-lang/cfg-if) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/cfg-if-1.0.5/LICENSE-APACHE), [LICENSE-MIT](third-party/cfg-if-1.0.5/LICENSE-MIT) |
| [cipher 0.5.2](https://github.com/RustCrypto/traits) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/cipher-0.5.2/LICENSE-APACHE), [LICENSE-MIT](third-party/cipher-0.5.2/LICENSE-MIT) |
| [cmov 0.5.4](https://github.com/RustCrypto/utils) | Apache-2.0 OR MIT | both | [LICENSE-APACHE](third-party/cmov-0.5.4/LICENSE-APACHE), [LICENSE-MIT](third-party/cmov-0.5.4/LICENSE-MIT) |
| [const-oid 0.10.3](https://github.com/RustCrypto/formats) | Apache-2.0 OR MIT | both | [LICENSE-APACHE](third-party/const-oid-0.10.3/LICENSE-APACHE), [LICENSE-MIT](third-party/const-oid-0.10.3/LICENSE-MIT) |
| [cookie 0.18.3](https://github.com/SergioBenitez/cookie-rs) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/cookie-0.18.3/LICENSE-APACHE), [LICENSE-MIT](third-party/cookie-0.18.3/LICENSE-MIT) |
| [cowfile 0.2.6](https://github.com/ATRAPSLLC/cowfile) | Apache-2.0 | both | [LICENSE](third-party/cowfile-0.2.6/LICENSE), [NOTICE](third-party/cowfile-0.2.6/NOTICE) |
| [cpubits 0.1.1](https://github.com/RustCrypto/utils) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/cpubits-0.1.1/LICENSE-APACHE), [LICENSE-MIT](third-party/cpubits-0.1.1/LICENSE-MIT) |
| [cpufeatures 0.2.17](https://github.com/RustCrypto/utils) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/cpufeatures-0.2.17/LICENSE-APACHE), [LICENSE-MIT](third-party/cpufeatures-0.2.17/LICENSE-MIT) |
| [cpufeatures 0.3.1](https://github.com/RustCrypto/utils) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/cpufeatures-0.3.1/LICENSE-APACHE), [LICENSE-MIT](third-party/cpufeatures-0.3.1/LICENSE-MIT) |
| [crc 3.4.0](https://github.com/mrhooray/crc-rs.git) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/crc-3.4.0/LICENSE-APACHE), [LICENSE-MIT](third-party/crc-3.4.0/LICENSE-MIT) |
| [crc-catalog 2.5.0](https://github.com/akhilles/crc-catalog.git) | MIT OR Apache-2.0 | both | [Apache-2.0.txt](third-party/crc-catalog-2.5.0/Apache-2.0.txt), [MIT.txt](third-party/crc-catalog-2.5.0/MIT.txt) |
| [crc32fast 1.5.6](https://github.com/srijs/rust-crc32fast) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/crc32fast-1.5.6/LICENSE-APACHE), [LICENSE-MIT](third-party/crc32fast-1.5.6/LICENSE-MIT) |
| [crossbeam-channel 0.5.17](https://github.com/crossbeam-rs/crossbeam) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/crossbeam-channel-0.5.17/LICENSE-APACHE), [LICENSE-MIT](third-party/crossbeam-channel-0.5.17/LICENSE-MIT), [LICENSE-THIRD-PARTY](third-party/crossbeam-channel-0.5.17/LICENSE-THIRD-PARTY) |
| [crossbeam-deque 0.8.8](https://github.com/crossbeam-rs/crossbeam) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/crossbeam-deque-0.8.8/LICENSE-APACHE), [LICENSE-MIT](third-party/crossbeam-deque-0.8.8/LICENSE-MIT) |
| [crossbeam-epoch 0.9.21](https://github.com/crossbeam-rs/crossbeam) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/crossbeam-epoch-0.9.21/LICENSE-APACHE), [LICENSE-MIT](third-party/crossbeam-epoch-0.9.21/LICENSE-MIT) |
| [crossbeam-skiplist 0.1.3](https://github.com/crossbeam-rs/crossbeam) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/crossbeam-skiplist-0.1.3/LICENSE-APACHE), [LICENSE-MIT](third-party/crossbeam-skiplist-0.1.3/LICENSE-MIT) |
| [crossbeam-utils 0.8.23](https://github.com/crossbeam-rs/crossbeam) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/crossbeam-utils-0.8.23/LICENSE-APACHE), [LICENSE-MIT](third-party/crossbeam-utils-0.8.23/LICENSE-MIT) |
| [crypto-common 0.1.7](https://github.com/RustCrypto/traits) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/crypto-common-0.1.7/LICENSE-APACHE), [LICENSE-MIT](third-party/crypto-common-0.1.7/LICENSE-MIT) |
| [crypto-common 0.2.2](https://github.com/RustCrypto/traits) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/crypto-common-0.2.2/LICENSE-APACHE), [LICENSE-MIT](third-party/crypto-common-0.2.2/LICENSE-MIT) |
| [cssparser 0.38.0](https://github.com/servo/rust-cssparser) | MPL-2.0 | Tauri | [LICENSE](third-party/cssparser-0.38.0/LICENSE) |
| [cssparser-macros 0.7.1](https://github.com/servo/rust-cssparser) | MPL-2.0 | Tauri | [LICENSE](third-party/cssparser-macros-0.7.1/LICENSE) |
| [ctor 1.0.14](https://github.com/mmastrac/linktime) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE](third-party/ctor-1.0.14/LICENSE-APACHE), [LICENSE-MIT](third-party/ctor-1.0.14/LICENSE-MIT) |
| [ctutils 0.4.8](https://github.com/RustCrypto/utils) | Apache-2.0 OR MIT | both | [LICENSE-APACHE](third-party/ctutils-0.4.8/LICENSE-APACHE), [LICENSE-MIT](third-party/ctutils-0.4.8/LICENSE-MIT) |
| [darling 0.24.1](https://github.com/TedDriggs/darling) | MIT | Tauri | [LICENSE](third-party/darling-0.24.1/LICENSE) |
| [darling_core 0.24.1](https://github.com/TedDriggs/darling) | MIT | Tauri | [LICENSE](third-party/darling_core-0.24.1/LICENSE) |
| [darling_macro 0.24.1](https://github.com/TedDriggs/darling) | MIT | Tauri | [LICENSE](third-party/darling_macro-0.24.1/LICENSE) |
| [dashmap 6.2.1](https://github.com/xacrimon/dashmap) | MIT | both | [LICENSE](third-party/dashmap-6.2.1/LICENSE) |
| [deranged 0.5.9](https://github.com/jhpratt/deranged) | MIT OR Apache-2.0 | Tauri | [LICENSE-Apache](third-party/deranged-0.5.9/LICENSE-Apache), [LICENSE-MIT](third-party/deranged-0.5.9/LICENSE-MIT) |
| [derive_more 2.1.1](https://github.com/JelteF/derive_more) | MIT | Tauri | [LICENSE](third-party/derive_more-2.1.1/LICENSE) |
| [derive_more-impl 2.1.1](https://github.com/JelteF/derive_more) | MIT | Tauri | [LICENSE](third-party/derive_more-impl-2.1.1/LICENSE) |
| [digest 0.10.7](https://github.com/RustCrypto/traits) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/digest-0.10.7/LICENSE-APACHE), [LICENSE-MIT](third-party/digest-0.10.7/LICENSE-MIT) |
| [digest 0.11.3](https://github.com/RustCrypto/traits) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/digest-0.11.3/LICENSE-APACHE), [LICENSE-MIT](third-party/digest-0.11.3/LICENSE-MIT) |
| [dirs 7.0.0](https://codeberg.org/dirs/dirs-rs) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/dirs-7.0.0/LICENSE-APACHE), [LICENSE-MIT](third-party/dirs-7.0.0/LICENSE-MIT) |
| [dirs-sys 0.5.0](https://github.com/dirs-dev/dirs-sys-rs) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/dirs-sys-0.5.0/LICENSE-APACHE), [LICENSE-MIT](third-party/dirs-sys-0.5.0/LICENSE-MIT) |
| [displaydoc 0.2.7](https://github.com/yaahc/displaydoc) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/displaydoc-0.2.7/LICENSE-APACHE), [LICENSE-MIT](third-party/displaydoc-0.2.7/LICENSE-MIT) |
| [dom_query 0.30.0](https://github.com/niklak/dom_query) | MIT | Tauri | [LICENSE](third-party/dom_query-0.30.0/LICENSE) |
| [dotscope 0.10.0](https://github.com/ATRAPSLLC/dotscope) | Apache-2.0 | both | [LICENSE](third-party/dotscope-0.10.0/LICENSE), [NOTICE](third-party/dotscope-0.10.0/NOTICE) |
| [dpi 0.1.2](https://github.com/rust-windowing/winit) | Apache-2.0 AND MIT | Tauri | [LICENSE](third-party/dpi-0.1.2/LICENSE), [LICENSE-LIBM-MIT](third-party/dpi-0.1.2/LICENSE-LIBM-MIT) |
| [dtoa 1.0.11](https://github.com/dtolnay/dtoa) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/dtoa-1.0.11/LICENSE-APACHE), [LICENSE-MIT](third-party/dtoa-1.0.11/LICENSE-MIT) |
| [dtoa-short 0.3.5](https://github.com/upsuper/dtoa-short) | MPL-2.0 | Tauri | [LICENSE](third-party/dtoa-short-0.3.5/LICENSE) |
| [dunce 1.0.5](https://gitlab.com/kornelski/dunce) | CC0-1.0 OR MIT-0 OR Apache-2.0 | Tauri | [LICENSE](third-party/dunce-1.0.5/LICENSE) |
| [dyn-clone 1.0.20](https://github.com/dtolnay/dyn-clone) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/dyn-clone-1.0.20/LICENSE-APACHE), [LICENSE-MIT](third-party/dyn-clone-1.0.20/LICENSE-MIT) |
| [ecb 0.2.1](https://github.com/RustCrypto/block-modes) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/ecb-0.2.1/LICENSE-APACHE), [LICENSE-MIT](third-party/ecb-0.2.1/LICENSE-MIT) |
| [either 1.19.0](https://github.com/rayon-rs/either) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/either-1.19.0/LICENSE-APACHE), [LICENSE-MIT](third-party/either-1.19.0/LICENSE-MIT) |
| [equivalent 1.0.3](https://github.com/indexmap-rs/equivalent) | Apache-2.0 OR MIT | both | [LICENSE-APACHE](third-party/equivalent-1.0.3/LICENSE-APACHE), [LICENSE-MIT](third-party/equivalent-1.0.3/LICENSE-MIT) |
| [erased-serde 0.4.11](https://github.com/dtolnay/erased-serde) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/erased-serde-0.4.11/LICENSE-APACHE), [LICENSE-MIT](third-party/erased-serde-0.4.11/LICENSE-MIT) |
| [fastrand 2.5.0](https://github.com/smol-rs/fastrand) | Apache-2.0 OR MIT | both | [LICENSE-APACHE](third-party/fastrand-2.5.0/LICENSE-APACHE), [LICENSE-MIT](third-party/fastrand-2.5.0/LICENSE-MIT) |
| [fdeflate 0.3.7](https://github.com/image-rs/fdeflate) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/fdeflate-0.3.7/LICENSE-APACHE), [LICENSE-MIT](third-party/fdeflate-0.3.7/LICENSE-MIT) |
| [flate2 1.1.11](https://github.com/rust-lang/flate2-rs) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/flate2-1.1.11/LICENSE-APACHE), [LICENSE-MIT](third-party/flate2-1.1.11/LICENSE-MIT) |
| [fnv 1.0.7](https://github.com/servo/rust-fnv) | Apache-2.0 / MIT | Tauri | [LICENSE-APACHE](third-party/fnv-1.0.7/LICENSE-APACHE), [LICENSE-MIT](third-party/fnv-1.0.7/LICENSE-MIT) |
| [foldhash 0.2.0](https://github.com/orlp/foldhash) | Zlib | Tauri | [LICENSE](third-party/foldhash-0.2.0/LICENSE) |
| [form_urlencoded 1.2.3](https://github.com/servo/rust-url) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/form_urlencoded-1.2.3/LICENSE-APACHE), [LICENSE-MIT](third-party/form_urlencoded-1.2.3/LICENSE-MIT) |
| [generic-array 0.14.7](https://github.com/fizyk20/generic-array.git) | MIT | both | [LICENSE](third-party/generic-array-0.14.7/LICENSE) |
| [getrandom 0.3.4](https://github.com/rust-random/getrandom) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/getrandom-0.3.4/LICENSE-APACHE), [LICENSE-MIT](third-party/getrandom-0.3.4/LICENSE-MIT) |
| [getrandom 0.4.3](https://github.com/rust-random/getrandom) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/getrandom-0.4.3/LICENSE-APACHE), [LICENSE-MIT](third-party/getrandom-0.4.3/LICENSE-MIT) |
| [glob 0.3.4](https://github.com/rust-lang/glob) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/glob-0.3.4/LICENSE-APACHE), [LICENSE-MIT](third-party/glob-0.3.4/LICENSE-MIT) |
| [goblin 0.10.7](https://github.com/m4b/goblin) | MIT | both | [LICENSE](third-party/goblin-0.10.7/LICENSE) |
| [hashbrown 0.14.5](https://github.com/rust-lang/hashbrown) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/hashbrown-0.14.5/LICENSE-APACHE), [LICENSE-MIT](third-party/hashbrown-0.14.5/LICENSE-MIT) |
| [hashbrown 0.17.2](https://github.com/rust-lang/hashbrown) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/hashbrown-0.17.2/LICENSE-APACHE), [LICENSE-MIT](third-party/hashbrown-0.17.2/LICENSE-MIT) |
| [heck 0.4.1](https://github.com/withoutboats/heck) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/heck-0.4.1/LICENSE-APACHE), [LICENSE-MIT](third-party/heck-0.4.1/LICENSE-MIT) |
| [heck 0.5.0](https://github.com/withoutboats/heck) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/heck-0.5.0/LICENSE-APACHE), [LICENSE-MIT](third-party/heck-0.5.0/LICENSE-MIT) |
| [hex 0.4.3](https://github.com/KokaKiwi/rust-hex) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/hex-0.4.3/LICENSE-APACHE), [LICENSE-MIT](third-party/hex-0.4.3/LICENSE-MIT) |
| [hmac 0.13.0](https://github.com/RustCrypto/MACs) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/hmac-0.13.0/LICENSE-APACHE), [LICENSE-MIT](third-party/hmac-0.13.0/LICENSE-MIT) |
| [html5ever 0.40.1](https://github.com/servo/html5ever) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/html5ever-0.40.1/LICENSE-APACHE), [LICENSE-MIT](third-party/html5ever-0.40.1/LICENSE-MIT) |
| [http 1.6.0](https://github.com/hyperium/http) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/http-1.6.0/LICENSE-APACHE), [LICENSE-MIT](third-party/http-1.6.0/LICENSE-MIT) |
| [hybrid-array 0.4.15](https://github.com/RustCrypto/hybrid-array) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/hybrid-array-0.4.15/LICENSE-APACHE), [LICENSE-MIT](third-party/hybrid-array-0.4.15/LICENSE-MIT) |
| [ico 0.6.0](https://github.com/mdsteele/rust-ico) | MIT | Tauri | [LICENSE](third-party/ico-0.6.0/LICENSE) |
| [icu_collections 2.4.0](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/icu_collections-2.4.0/LICENSE) |
| [icu_locale_core 2.4.0](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/icu_locale_core-2.4.0/LICENSE) |
| [icu_normalizer 2.4.0](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/icu_normalizer-2.4.0/LICENSE) |
| [icu_normalizer_data 2.4.0](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/icu_normalizer_data-2.4.0/LICENSE) |
| [icu_properties 2.4.0](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/icu_properties-2.4.0/LICENSE) |
| [icu_properties_data 2.4.0](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/icu_properties_data-2.4.0/LICENSE) |
| [icu_provider 2.4.0](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/icu_provider-2.4.0/LICENSE) |
| [ident_case 1.0.1](https://github.com/TedDriggs/ident_case) | MIT/Apache-2.0 | Tauri | [LICENSE](third-party/ident_case-1.0.1/LICENSE) |
| [idna 1.1.0](https://github.com/servo/rust-url/) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/idna-1.1.0/LICENSE-APACHE), [LICENSE-MIT](third-party/idna-1.1.0/LICENSE-MIT) |
| [idna_adapter 1.2.2](https://github.com/hsivonen/idna_adapter) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE](third-party/idna_adapter-1.2.2/LICENSE-APACHE), [LICENSE-MIT](third-party/idna_adapter-1.2.2/LICENSE-MIT) |
| [indexmap 2.14.2](https://github.com/indexmap-rs/indexmap) | Apache-2.0 OR MIT | both | [LICENSE-APACHE](third-party/indexmap-2.14.2/LICENSE-APACHE), [LICENSE-MIT](third-party/indexmap-2.14.2/LICENSE-MIT) |
| [infer 0.22.0](https://github.com/bojand/infer) | MIT | Tauri | [LICENSE](third-party/infer-0.22.0/LICENSE) |
| [inout 0.2.6](https://github.com/RustCrypto/utils) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/inout-0.2.6/LICENSE-APACHE), [LICENSE-MIT](third-party/inout-0.2.6/LICENSE-MIT) |
| [itoa 1.0.19](https://github.com/dtolnay/itoa) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/itoa-1.0.19/LICENSE-APACHE), [LICENSE-MIT](third-party/itoa-1.0.19/LICENSE-MIT) |
| [json-patch 5.0.0](https://github.com/idubrov/json-patch) | MIT/Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/json-patch-5.0.0/LICENSE-APACHE), [LICENSE-MIT](third-party/json-patch-5.0.0/LICENSE-MIT) |
| [jsonptr 0.8.2](https://github.com/chanced/jsonptr) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/jsonptr-0.8.2/LICENSE-APACHE), [LICENSE-MIT](third-party/jsonptr-0.8.2/LICENSE-MIT) |
| [keyboard-types 0.8.3](https://github.com/rust-windowing/keyboard-types) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/keyboard-types-0.8.3/LICENSE-APACHE), [LICENSE-MIT](third-party/keyboard-types-0.8.3/LICENSE-MIT) |
| [libc 0.2.191](https://github.com/rust-lang/libc) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/libc-0.2.191/LICENSE-APACHE), [LICENSE-MIT](third-party/libc-0.2.191/LICENSE-MIT) |
| [litemap 0.8.3](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/litemap-0.8.3/LICENSE) |
| [lock_api 0.4.14](https://github.com/Amanieu/parking_lot) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/lock_api-0.4.14/LICENSE-APACHE), [LICENSE-MIT](third-party/lock_api-0.4.14/LICENSE-MIT) |
| [log 0.4.35](https://github.com/rust-lang/log) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/log-0.4.35/LICENSE-APACHE), [LICENSE-MIT](third-party/log-0.4.35/LICENSE-MIT) |
| [lzma-rs 0.3.0](https://github.com/gendx/lzma-rs) | MIT | both | [LICENSE](third-party/lzma-rs-0.3.0/LICENSE) |
| [markup5ever 0.40.0](https://github.com/servo/html5ever) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/markup5ever-0.40.0/LICENSE-APACHE), [LICENSE-MIT](third-party/markup5ever-0.40.0/LICENSE-MIT) |
| [memchr 2.8.3](https://github.com/BurntSushi/memchr) | Unlicense OR MIT | Win32 | [COPYING](third-party/memchr-2.8.3/COPYING), [LICENSE-MIT](third-party/memchr-2.8.3/LICENSE-MIT) |
| [memchr 2.8.4](https://github.com/BurntSushi/memchr) | Unlicense OR MIT | Tauri | [COPYING](third-party/memchr-2.8.4/COPYING), [LICENSE-MIT](third-party/memchr-2.8.4/LICENSE-MIT) |
| [memmap2 0.9.12](https://github.com/RazrFalcon/memmap2-rs) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/memmap2-0.9.12/LICENSE-APACHE), [LICENSE-MIT](third-party/memmap2-0.9.12/LICENSE-MIT) |
| [mime 0.3.18](https://github.com/hyperium/mime) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/mime-0.3.18/LICENSE-APACHE), [LICENSE-MIT](third-party/mime-0.3.18/LICENSE-MIT) |
| [miniz_oxide 0.8.9](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) | MIT OR Zlib OR Apache-2.0 | Tauri | [LICENSE](third-party/miniz_oxide-0.8.9/LICENSE), [LICENSE-APACHE.md](third-party/miniz_oxide-0.8.9/LICENSE-APACHE.md), [LICENSE-MIT.md](third-party/miniz_oxide-0.8.9/LICENSE-MIT.md), [LICENSE-ZLIB.md](third-party/miniz_oxide-0.8.9/LICENSE-ZLIB.md) |
| [miniz_oxide 0.9.1](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) | MIT OR Zlib OR Apache-2.0 | both | [LICENSE](third-party/miniz_oxide-0.9.1/LICENSE), [LICENSE-APACHE.md](third-party/miniz_oxide-0.9.1/LICENSE-APACHE.md), [LICENSE-MIT.md](third-party/miniz_oxide-0.9.1/LICENSE-MIT.md), [LICENSE-ZLIB.md](third-party/miniz_oxide-0.9.1/LICENSE-ZLIB.md) |
| [muda 0.22.2](https://github.com/tauri-apps/muda) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE](third-party/muda-0.22.2/LICENSE-APACHE), [LICENSE-MIT](third-party/muda-0.22.2/LICENSE-MIT), [LICENSE.spdx](third-party/muda-0.22.2/LICENSE.spdx) |
| [new_debug_unreachable 1.0.6](https://github.com/mbrubeck/rust-debug-unreachable) | MIT | Tauri | [LICENSE-MIT](third-party/new_debug_unreachable-1.0.6/LICENSE-MIT) |
| [num-conv 0.2.2](https://github.com/jhpratt/num-conv) | MIT OR Apache-2.0 | Tauri | [LICENSE-Apache](third-party/num-conv-0.2.2/LICENSE-Apache), [LICENSE-MIT](third-party/num-conv-0.2.2/LICENSE-MIT) |
| [num_enum 0.7.6](https://github.com/illicitonion/num_enum) | BSD-3-Clause OR MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/num_enum-0.7.6/LICENSE-APACHE), [LICENSE-BSD](third-party/num_enum-0.7.6/LICENSE-BSD), [LICENSE-MIT](third-party/num_enum-0.7.6/LICENSE-MIT) |
| [num_enum_derive 0.7.6](https://github.com/illicitonion/num_enum) | BSD-3-Clause OR MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/num_enum_derive-0.7.6/LICENSE-APACHE), [LICENSE-BSD](third-party/num_enum_derive-0.7.6/LICENSE-BSD), [LICENSE-MIT](third-party/num_enum_derive-0.7.6/LICENSE-MIT) |
| [once_cell 1.21.4](https://github.com/matklad/once_cell) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/once_cell-1.21.4/LICENSE-APACHE), [LICENSE-MIT](third-party/once_cell-1.21.4/LICENSE-MIT) |
| [option-ext 0.2.0](https://github.com/soc/option-ext.git) | MPL-2.0 | Tauri | [LICENSE.txt](third-party/option-ext-0.2.0/LICENSE.txt) |
| [ouroboros 0.18.5](https://github.com/someguynamedjosh/ouroboros) | MIT OR Apache-2.0 | both | [LICENSE_APACHE](third-party/ouroboros-0.18.5/LICENSE_APACHE), [LICENSE_MIT](third-party/ouroboros-0.18.5/LICENSE_MIT) |
| [ouroboros_macro 0.18.5](https://github.com/someguynamedjosh/ouroboros) | MIT OR Apache-2.0 | both | [LICENSE_APACHE](third-party/ouroboros_macro-0.18.5/LICENSE_APACHE), [LICENSE_MIT](third-party/ouroboros_macro-0.18.5/LICENSE_MIT) |
| [parking_lot 0.12.5](https://github.com/Amanieu/parking_lot) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/parking_lot-0.12.5/LICENSE-APACHE), [LICENSE-MIT](third-party/parking_lot-0.12.5/LICENSE-MIT) |
| [parking_lot_core 0.9.12](https://github.com/Amanieu/parking_lot) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/parking_lot_core-0.9.12/LICENSE-APACHE), [LICENSE-MIT](third-party/parking_lot_core-0.9.12/LICENSE-MIT) |
| [pbkdf2 0.13.0](https://github.com/RustCrypto/password-hashes) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/pbkdf2-0.13.0/LICENSE-APACHE), [LICENSE-MIT](third-party/pbkdf2-0.13.0/LICENSE-MIT) |
| [percent-encoding 2.3.2](https://github.com/servo/rust-url/) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/percent-encoding-2.3.2/LICENSE-APACHE), [LICENSE-MIT](third-party/percent-encoding-2.3.2/LICENSE-MIT) |
| [phf 0.14.0](https://github.com/rust-phf/rust-phf) | MIT | Tauri | [LICENSE](third-party/phf-0.14.0/LICENSE) |
| [phf_generator 0.14.0](https://github.com/rust-phf/rust-phf) | MIT | Tauri | [LICENSE](third-party/phf_generator-0.14.0/LICENSE) |
| [phf_macros 0.14.0](https://github.com/rust-phf/rust-phf) | MIT | Tauri | [LICENSE](third-party/phf_macros-0.14.0/LICENSE) |
| [phf_shared 0.14.0](https://github.com/rust-phf/rust-phf) | MIT | Tauri | [LICENSE](third-party/phf_shared-0.14.0/LICENSE) |
| [pin-project-lite 0.2.19](https://github.com/taiki-e/pin-project-lite) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE](third-party/pin-project-lite-0.2.19/LICENSE-APACHE), [LICENSE-MIT](third-party/pin-project-lite-0.2.19/LICENSE-MIT) |
| [plain 0.2.3](https://github.com/randomites/plain) | MIT/Apache-2.0 | both | [LICENSE-APACHE](third-party/plain-0.2.3/LICENSE-APACHE), [LICENSE-MIT](third-party/plain-0.2.3/LICENSE-MIT) |
| [plist 1.10.5](https://github.com/ebarnard/rust-plist/) | MIT | Tauri | [LICENCE](third-party/plist-1.10.5/LICENCE) |
| [png 0.18.1](https://github.com/image-rs/image-png) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/png-0.18.1/LICENSE-APACHE), [LICENSE-MIT](third-party/png-0.18.1/LICENSE-MIT) |
| [potential_utf 0.1.6](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/potential_utf-0.1.6/LICENSE) |
| [powerfmt 0.2.1](https://github.com/jhpratt/powerfmt) | MIT OR Apache-2.0 | Tauri | [LICENSE-Apache](third-party/powerfmt-0.2.1/LICENSE-Apache), [LICENSE-MIT](third-party/powerfmt-0.2.1/LICENSE-MIT) |
| [precomputed-hash 0.1.1](https://github.com/emilio/precomputed-hash) | MIT | Tauri | [LICENSE](third-party/precomputed-hash-0.1.1/LICENSE) |
| [proc-macro-crate 3.5.0](https://github.com/bkchr/proc-macro-crate) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/proc-macro-crate-3.5.0/LICENSE-APACHE), [LICENSE-MIT](third-party/proc-macro-crate-3.5.0/LICENSE-MIT) |
| [proc-macro2 1.0.107](https://github.com/dtolnay/proc-macro2) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/proc-macro2-1.0.107/LICENSE-APACHE), [LICENSE-MIT](third-party/proc-macro2-1.0.107/LICENSE-MIT) |
| [proc-macro2-diagnostics 0.10.1](https://github.com/SergioBenitez/proc-macro2-diagnostics) | MIT/Apache-2.0 | both | [LICENSE-APACHE](third-party/proc-macro2-diagnostics-0.10.1/LICENSE-APACHE), [LICENSE-MIT](third-party/proc-macro2-diagnostics-0.10.1/LICENSE-MIT) |
| [quick-xml 0.42.0](https://github.com/tafia/quick-xml) | MIT | both | [LICENSE-MIT.md](third-party/quick-xml-0.42.0/LICENSE-MIT.md) |
| [quote 1.0.47](https://github.com/dtolnay/quote) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/quote-1.0.47/LICENSE-APACHE), [LICENSE-MIT](third-party/quote-1.0.47/LICENSE-MIT) |
| [raw-window-handle 0.6.2](https://github.com/rust-windowing/raw-window-handle) | MIT OR Apache-2.0 OR Zlib | Tauri | [LICENSE-APACHE.md](third-party/raw-window-handle-0.6.2/LICENSE-APACHE.md), [LICENSE-MIT.md](third-party/raw-window-handle-0.6.2/LICENSE-MIT.md), [LICENSE-ZLIB.md](third-party/raw-window-handle-0.6.2/LICENSE-ZLIB.md) |
| [rayon 1.12.0](https://github.com/rayon-rs/rayon) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/rayon-1.12.0/LICENSE-APACHE), [LICENSE-MIT](third-party/rayon-1.12.0/LICENSE-MIT) |
| [rayon-core 1.13.0](https://github.com/rayon-rs/rayon) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/rayon-core-1.13.0/LICENSE-APACHE), [LICENSE-MIT](third-party/rayon-core-1.13.0/LICENSE-MIT) |
| [regex 1.13.2](https://github.com/rust-lang/regex) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/regex-1.13.2/LICENSE-APACHE), [LICENSE-MIT](third-party/regex-1.13.2/LICENSE-MIT) |
| [regex-automata 0.4.19](https://github.com/rust-lang/regex) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/regex-automata-0.4.19/LICENSE-APACHE), [LICENSE-MIT](third-party/regex-automata-0.4.19/LICENSE-MIT) |
| [regex-syntax 0.8.12](https://github.com/rust-lang/regex) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/regex-syntax-0.8.12/LICENSE-APACHE), [LICENSE-MIT](third-party/regex-syntax-0.8.12/LICENSE-MIT) |
| [rustc-hash 2.1.3](https://github.com/rust-lang/rustc-hash) | Apache-2.0 OR MIT | Win32 | [LICENSE-APACHE](third-party/rustc-hash-2.1.3/LICENSE-APACHE), [LICENSE-MIT](third-party/rustc-hash-2.1.3/LICENSE-MIT) |
| [rustc-hash 2.1.4](https://github.com/rust-lang/rustc-hash) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE](third-party/rustc-hash-2.1.4/LICENSE-APACHE), [LICENSE-MIT](third-party/rustc-hash-2.1.4/LICENSE-MIT) |
| [rustc_apfloat 0.2.3+llvm-462a31f5a5ab](https://github.com/rust-lang/rustc_apfloat) | Apache-2.0 WITH LLVM-exception | both | [LICENSE-DETAILS.md](third-party/rustc_apfloat-0.2.3+llvm-462a31f5a5ab/LICENSE-DETAILS.md), [LICENSE.txt](third-party/rustc_apfloat-0.2.3+llvm-462a31f5a5ab/LICENSE.txt) |
| [rustversion 1.0.23](https://github.com/dtolnay/rustversion) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/rustversion-1.0.23/LICENSE-APACHE), [LICENSE-MIT](third-party/rustversion-1.0.23/LICENSE-MIT) |
| [same-file 1.0.6](https://github.com/BurntSushi/same-file) | Unlicense/MIT | Tauri | [COPYING](third-party/same-file-1.0.6/COPYING), [LICENSE-MIT](third-party/same-file-1.0.6/LICENSE-MIT) |
| [schemars 0.8.22](https://github.com/GREsau/schemars) | MIT | Tauri | [LICENSE](third-party/schemars-0.8.22/LICENSE) |
| [schemars_derive 0.8.22](https://github.com/GREsau/schemars) | MIT | Tauri | [LICENSE](third-party/schemars_derive-0.8.22/LICENSE) |
| [scopeguard 1.2.0](https://github.com/bluss/scopeguard) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/scopeguard-1.2.0/LICENSE-APACHE), [LICENSE-MIT](third-party/scopeguard-1.2.0/LICENSE-MIT) |
| [scroll 0.13.0](https://github.com/m4b/scroll) | MIT | both | [LICENSE](third-party/scroll-0.13.0/LICENSE) |
| [scroll_derive 0.13.2](https://github.com/m4b/scroll) | MIT | both | [LICENSE](third-party/scroll_derive-0.13.2/LICENSE) |
| [selectors 0.41.0](https://github.com/servo/stylo) | MPL-2.0 | Tauri | [MPL-2.0.txt](third-party/selectors-0.41.0/MPL-2.0.txt) |
| [semver 1.0.28](https://github.com/dtolnay/semver) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/semver-1.0.28/LICENSE-APACHE), [LICENSE-MIT](third-party/semver-1.0.28/LICENSE-MIT) |
| [serde 1.0.229](https://github.com/serde-rs/serde) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/serde-1.0.229/LICENSE-APACHE), [LICENSE-MIT](third-party/serde-1.0.229/LICENSE-MIT) |
| [serde-untagged 0.1.9](https://github.com/dtolnay/serde-untagged) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/serde-untagged-0.1.9/LICENSE-APACHE), [LICENSE-MIT](third-party/serde-untagged-0.1.9/LICENSE-MIT) |
| [serde_core 1.0.229](https://github.com/serde-rs/serde) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/serde_core-1.0.229/LICENSE-APACHE), [LICENSE-MIT](third-party/serde_core-1.0.229/LICENSE-MIT) |
| [serde_derive 1.0.229](https://github.com/serde-rs/serde) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/serde_derive-1.0.229/LICENSE-APACHE), [LICENSE-MIT](third-party/serde_derive-1.0.229/LICENSE-MIT) |
| [serde_derive_internals 0.29.1](https://github.com/serde-rs/serde) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/serde_derive_internals-0.29.1/LICENSE-APACHE), [LICENSE-MIT](third-party/serde_derive_internals-0.29.1/LICENSE-MIT) |
| [serde_json 1.0.154](https://github.com/serde-rs/json) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/serde_json-1.0.154/LICENSE-APACHE), [LICENSE-MIT](third-party/serde_json-1.0.154/LICENSE-MIT) |
| [serde_repr 0.1.21](https://github.com/dtolnay/serde-repr) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/serde_repr-0.1.21/LICENSE-APACHE), [LICENSE-MIT](third-party/serde_repr-0.1.21/LICENSE-MIT) |
| [serde_spanned 0.6.9](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/serde_spanned-0.6.9/LICENSE-APACHE), [LICENSE-MIT](third-party/serde_spanned-0.6.9/LICENSE-MIT) |
| [serde_spanned 1.1.3](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/serde_spanned-1.1.3/LICENSE-APACHE), [LICENSE-MIT](third-party/serde_spanned-1.1.3/LICENSE-MIT) |
| [serde_with 3.25.0](https://github.com/jonasbb/serde_with/) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/serde_with-3.25.0/LICENSE-APACHE), [LICENSE-MIT](third-party/serde_with-3.25.0/LICENSE-MIT) |
| [serde_with_macros 3.25.0](https://github.com/jonasbb/serde_with/) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/serde_with_macros-3.25.0/LICENSE-APACHE), [LICENSE-MIT](third-party/serde_with_macros-3.25.0/LICENSE-MIT) |
| [serialize-to-javascript 0.1.2](https://github.com/chippers/serialize-to-javascript) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/serialize-to-javascript-0.1.2/LICENSE-APACHE), [LICENSE-MIT](third-party/serialize-to-javascript-0.1.2/LICENSE-MIT) |
| [serialize-to-javascript-impl 0.1.2](https://github.com/chippers/serialize-to-javascript) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/serialize-to-javascript-impl-0.1.2/LICENSE-APACHE), [LICENSE-MIT](third-party/serialize-to-javascript-impl-0.1.2/LICENSE-MIT) |
| [servo_arc 0.5.0](https://github.com/servo/stylo) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/servo_arc-0.5.0/LICENSE-APACHE), [LICENSE-MIT](third-party/servo_arc-0.5.0/LICENSE-MIT) |
| [sha2 0.10.9](https://github.com/RustCrypto/hashes) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/sha2-0.10.9/LICENSE-APACHE), [LICENSE-MIT](third-party/sha2-0.10.9/LICENSE-MIT) |
| [sha2 0.11.3](https://github.com/RustCrypto/hashes) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/sha2-0.11.3/LICENSE-APACHE), [LICENSE-MIT](third-party/sha2-0.11.3/LICENSE-MIT) |
| [simd-adler32 0.3.10](https://github.com/mcountryman/simd-adler32) | MIT | both | [LICENSE.md](third-party/simd-adler32-0.3.10/LICENSE.md) |
| [siphasher 1.0.4](https://github.com/jedisct1/rust-siphash) | MIT OR Apache-2.0 | Tauri | [COPYING](third-party/siphasher-1.0.4/COPYING), [LICENSE-APACHE](third-party/siphasher-1.0.4/LICENSE-APACHE), [LICENSE-MIT](third-party/siphasher-1.0.4/LICENSE-MIT) |
| [smallvec 1.16.6](https://github.com/smallvec/smallvec) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/smallvec-1.16.6/LICENSE-APACHE), [LICENSE-MIT](third-party/smallvec-1.16.6/LICENSE-MIT) |
| [softbuffer 0.4.8](https://github.com/rust-windowing/softbuffer) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/softbuffer-0.4.8/LICENSE-APACHE), [LICENSE-MIT](third-party/softbuffer-0.4.8/LICENSE-MIT) |
| [stable_deref_trait 1.2.1](https://github.com/storyyeller/stable_deref_trait) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/stable_deref_trait-1.2.1/LICENSE-APACHE), [LICENSE-MIT](third-party/stable_deref_trait-1.2.1/LICENSE-MIT) |
| [static_assertions 1.1.0](https://github.com/nvzqz/static-assertions-rs) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/static_assertions-1.1.0/LICENSE-APACHE), [LICENSE-MIT](third-party/static_assertions-1.1.0/LICENSE-MIT) |
| [string_cache 0.11.0](https://github.com/servo/string-cache) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/string_cache-0.11.0/LICENSE-APACHE), [LICENSE-MIT](third-party/string_cache-0.11.0/LICENSE-MIT) |
| [strsim 0.11.1](https://github.com/rapidfuzz/strsim-rs) | MIT | Tauri | [LICENSE](third-party/strsim-0.11.1/LICENSE) |
| [strum 0.28.0](https://github.com/Peternator7/strum) | MIT | both | [LICENSE](third-party/strum-0.28.0/LICENSE) |
| [strum_macros 0.28.0](https://github.com/Peternator7/strum) | MIT | both | [LICENSE](third-party/strum_macros-0.28.0/LICENSE) |
| [syn 2.0.119](https://github.com/dtolnay/syn) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/syn-2.0.119/LICENSE-APACHE), [LICENSE-MIT](third-party/syn-2.0.119/LICENSE-MIT) |
| [syn 3.0.10](https://github.com/dtolnay/syn) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/syn-3.0.10/LICENSE-APACHE), [LICENSE-MIT](third-party/syn-3.0.10/LICENSE-MIT) |
| [synstructure 0.14.0](https://github.com/mystor/synstructure) | MIT | Tauri | [LICENSE](third-party/synstructure-0.14.0/LICENSE) |
| [tao 0.38.0](https://github.com/tauri-apps/tao) | Apache-2.0 | Tauri | [LICENSE](third-party/tao-0.38.0/LICENSE), [LICENSE.spdx](third-party/tao-0.38.0/LICENSE.spdx) |
| [tauri 2.13.0](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE-2.0](third-party/tauri-2.13.0/LICENSE-APACHE-2.0), [LICENSE-MIT](third-party/tauri-2.13.0/LICENSE-MIT) |
| [tauri-codegen 2.8.0](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE-2.0](third-party/tauri-codegen-2.8.0/LICENSE-APACHE-2.0), [LICENSE-MIT](third-party/tauri-codegen-2.8.0/LICENSE-MIT) |
| [tauri-macros 2.8.0](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE-2.0](third-party/tauri-macros-2.8.0/LICENSE-APACHE-2.0), [LICENSE-MIT](third-party/tauri-macros-2.8.0/LICENSE-MIT) |
| [tauri-runtime 2.13.0](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE-2.0](third-party/tauri-runtime-2.13.0/LICENSE-APACHE-2.0), [LICENSE-MIT](third-party/tauri-runtime-2.13.0/LICENSE-MIT) |
| [tauri-runtime-wry 2.13.0](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE-2.0](third-party/tauri-runtime-wry-2.13.0/LICENSE-APACHE-2.0), [LICENSE-MIT](third-party/tauri-runtime-wry-2.13.0/LICENSE-MIT) |
| [tauri-utils 2.11.0](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE-2.0](third-party/tauri-utils-2.11.0/LICENSE-APACHE-2.0), [LICENSE-MIT](third-party/tauri-utils-2.11.0/LICENSE-MIT) |
| [tempfile 3.27.0](https://github.com/Stebalien/tempfile) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/tempfile-3.27.0/LICENSE-APACHE), [LICENSE-MIT](third-party/tempfile-3.27.0/LICENSE-MIT) |
| [tendril 0.5.1](https://github.com/servo/html5ever) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/tendril-0.5.1/LICENSE-APACHE), [LICENSE-MIT](third-party/tendril-0.5.1/LICENSE-MIT) |
| [thiserror 2.0.21](https://github.com/dtolnay/thiserror) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/thiserror-2.0.21/LICENSE-APACHE), [LICENSE-MIT](third-party/thiserror-2.0.21/LICENSE-MIT) |
| [thiserror-impl 2.0.21](https://github.com/dtolnay/thiserror) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/thiserror-impl-2.0.21/LICENSE-APACHE), [LICENSE-MIT](third-party/thiserror-impl-2.0.21/LICENSE-MIT) |
| [time 0.3.55](https://github.com/time-rs/time) | MIT OR Apache-2.0 | Tauri | [LICENSE-Apache](third-party/time-0.3.55/LICENSE-Apache), [LICENSE-MIT](third-party/time-0.3.55/LICENSE-MIT) |
| [time-core 0.1.9](https://github.com/time-rs/time) | MIT OR Apache-2.0 | Tauri | [LICENSE-Apache](third-party/time-core-0.1.9/LICENSE-Apache), [LICENSE-MIT](third-party/time-core-0.1.9/LICENSE-MIT) |
| [time-macros 0.2.32](https://github.com/time-rs/time) | MIT OR Apache-2.0 | Tauri | [LICENSE-Apache](third-party/time-macros-0.2.32/LICENSE-Apache), [LICENSE-MIT](third-party/time-macros-0.2.32/LICENSE-MIT) |
| [tinystr 0.8.5](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/tinystr-0.8.5/LICENSE) |
| [tokio 1.54.1](https://github.com/tokio-rs/tokio) | MIT | Tauri | [LICENSE](third-party/tokio-1.54.1/LICENSE) |
| [toml 0.8.23](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/toml-0.8.23/LICENSE-APACHE), [LICENSE-MIT](third-party/toml-0.8.23/LICENSE-MIT) |
| [toml 1.2.3+spec-1.1.0](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/toml-1.2.3+spec-1.1.0/LICENSE-APACHE), [LICENSE-MIT](third-party/toml-1.2.3+spec-1.1.0/LICENSE-MIT) |
| [toml_datetime 0.6.11](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/toml_datetime-0.6.11/LICENSE-APACHE), [LICENSE-MIT](third-party/toml_datetime-0.6.11/LICENSE-MIT) |
| [toml_datetime 1.1.3+spec-1.1.0](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/toml_datetime-1.1.3+spec-1.1.0/LICENSE-APACHE), [LICENSE-MIT](third-party/toml_datetime-1.1.3+spec-1.1.0/LICENSE-MIT) |
| [toml_edit 0.22.27](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/toml_edit-0.22.27/LICENSE-APACHE), [LICENSE-MIT](third-party/toml_edit-0.22.27/LICENSE-MIT) |
| [toml_edit 0.25.21+spec-1.1.0](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/toml_edit-0.25.21+spec-1.1.0/LICENSE-APACHE), [LICENSE-MIT](third-party/toml_edit-0.25.21+spec-1.1.0/LICENSE-MIT) |
| [toml_parser 1.1.7+spec-1.1.0](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/toml_parser-1.1.7+spec-1.1.0/LICENSE-APACHE), [LICENSE-MIT](third-party/toml_parser-1.1.7+spec-1.1.0/LICENSE-MIT) |
| [toml_write 0.1.2](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/toml_write-0.1.2/LICENSE-APACHE), [LICENSE-MIT](third-party/toml_write-0.1.2/LICENSE-MIT) |
| [toml_writer 1.2.0+spec-1.1.0](https://github.com/toml-rs/toml) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/toml_writer-1.2.0+spec-1.1.0/LICENSE-APACHE), [LICENSE-MIT](third-party/toml_writer-1.2.0+spec-1.1.0/LICENSE-MIT) |
| [tracing 0.1.44](https://github.com/tokio-rs/tracing) | MIT | Tauri | [LICENSE](third-party/tracing-0.1.44/LICENSE) |
| [tracing-core 0.1.36](https://github.com/tokio-rs/tracing) | MIT | Tauri | [LICENSE](third-party/tracing-core-0.1.36/LICENSE) |
| [typeid 1.0.3](https://github.com/dtolnay/typeid) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/typeid-1.0.3/LICENSE-APACHE), [LICENSE-MIT](third-party/typeid-1.0.3/LICENSE-MIT) |
| [typenum 1.20.1](https://github.com/paholg/typenum) | MIT OR Apache-2.0 | both | [LICENSE](third-party/typenum-1.20.1/LICENSE), [LICENSE-APACHE](third-party/typenum-1.20.1/LICENSE-APACHE), [LICENSE-MIT](third-party/typenum-1.20.1/LICENSE-MIT) |
| [uguid 2.2.1](https://github.com/google/gpt-disk-rs) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/uguid-2.2.1/LICENSE-APACHE), [LICENSE-MIT](third-party/uguid-2.2.1/LICENSE-MIT) |
| [unicode-ident 1.0.27](https://github.com/dtolnay/unicode-ident) | (MIT OR Apache-2.0) AND Unicode-3.0 | both | [LICENSE-APACHE](third-party/unicode-ident-1.0.27/LICENSE-APACHE), [LICENSE-MIT](third-party/unicode-ident-1.0.27/LICENSE-MIT), [LICENSE-UNICODE](third-party/unicode-ident-1.0.27/LICENSE-UNICODE) |
| [unicode-segmentation 1.13.3](https://github.com/unicode-rs/unicode-segmentation) | MIT OR Apache-2.0 | Tauri | [COPYRIGHT](third-party/unicode-segmentation-1.13.3/COPYRIGHT), [LICENSE-APACHE](third-party/unicode-segmentation-1.13.3/LICENSE-APACHE), [LICENSE-MIT](third-party/unicode-segmentation-1.13.3/LICENSE-MIT) |
| [url 2.5.9](https://github.com/servo/rust-url) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/url-2.5.9/LICENSE-APACHE), [LICENSE-MIT](third-party/url-2.5.9/LICENSE-MIT) |
| [urlpattern 0.6.0](https://github.com/denoland/rust-urlpattern) | MIT | Tauri | [LICENSE](third-party/urlpattern-0.6.0/LICENSE) |
| [utf8_iter 1.1.0](https://github.com/hsivonen/utf8_iter) | Apache-2.0 OR MIT | Tauri | [COPYRIGHT](third-party/utf8_iter-1.1.0/COPYRIGHT), [LICENSE-APACHE](third-party/utf8_iter-1.1.0/LICENSE-APACHE), [LICENSE-MIT](third-party/utf8_iter-1.1.0/LICENSE-MIT) |
| [utf_types 1.0.0](https://github.com/hsivonen/utf_types) | Apache-2.0 OR MIT | Tauri | [COPYRIGHT](third-party/utf_types-1.0.0/COPYRIGHT), [LICENSE-APACHE](third-party/utf_types-1.0.0/LICENSE-APACHE), [LICENSE-MIT](third-party/utf_types-1.0.0/LICENSE-MIT) |
| [uuid 1.29.3](https://github.com/uuid-rs/uuid) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE](third-party/uuid-1.29.3/LICENSE-APACHE), [LICENSE-MIT](third-party/uuid-1.29.3/LICENSE-MIT) |
| [walkdir 2.5.1](https://github.com/BurntSushi/walkdir) | Unlicense/MIT | Tauri | [COPYING](third-party/walkdir-2.5.1/COPYING), [LICENSE-MIT](third-party/walkdir-2.5.1/LICENSE-MIT) |
| [web-time 1.1.0](https://github.com/daxpedda/web-time) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/web-time-1.1.0/LICENSE-APACHE), [LICENSE-MIT](third-party/web-time-1.1.0/LICENSE-MIT) |
| [web_atoms 0.3.0](https://github.com/servo/html5ever) | MIT OR Apache-2.0 | Tauri | [LICENSE-APACHE](third-party/web_atoms-0.3.0/LICENSE-APACHE), [LICENSE-MIT](third-party/web_atoms-0.3.0/LICENSE-MIT) |
| [webview2-com 0.39.1](https://github.com/wravery/webview2-rs) | MIT | Tauri | [LICENSE](third-party/webview2-com-0.39.1/LICENSE) |
| [webview2-com-macros 0.8.1](https://github.com/wravery/webview2-rs) | MIT | Tauri | [LICENSE](third-party/webview2-com-macros-0.8.1/LICENSE) |
| [webview2-com-sys 0.39.1](https://github.com/wravery/webview2-rs) | MIT | Tauri | [LICENSE](third-party/webview2-com-sys-0.39.1/LICENSE) |
| [widestring 1.2.1](https://github.com/VoidStarKat/widestring-rs) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/widestring-1.2.1/LICENSE-APACHE), [LICENSE-MIT](third-party/widestring-1.2.1/LICENSE-MIT) |
| [winapi-util 0.1.11](https://github.com/BurntSushi/winapi-util) | Unlicense OR MIT | Tauri | [COPYING](third-party/winapi-util-0.1.11/COPYING), [LICENSE-MIT](third-party/winapi-util-0.1.11/LICENSE-MIT) |
| [window-vibrancy 0.8.1](https://github.com/tauri-apps/tauri-plugin-vibrancy) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE](third-party/window-vibrancy-0.8.1/LICENSE-APACHE), [LICENSE-MIT](third-party/window-vibrancy-0.8.1/LICENSE-MIT), [LICENSE.spdx](third-party/window-vibrancy-0.8.1/LICENSE.spdx) |
| [windows 0.62.2](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | Tauri | [license-apache-2.0](third-party/windows-0.62.2/license-apache-2.0), [license-mit](third-party/windows-0.62.2/license-mit) |
| [windows-collections 0.3.2](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | Tauri | [license-apache-2.0](third-party/windows-collections-0.3.2/license-apache-2.0), [license-mit](third-party/windows-collections-0.3.2/license-mit) |
| [windows-core 0.62.2](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | Tauri | [license-apache-2.0](third-party/windows-core-0.62.2/license-apache-2.0), [license-mit](third-party/windows-core-0.62.2/license-mit) |
| [windows-future 0.3.2](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | Tauri | [license-apache-2.0](third-party/windows-future-0.3.2/license-apache-2.0), [license-mit](third-party/windows-future-0.3.2/license-mit) |
| [windows-implement 0.60.2](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | Tauri | [license-apache-2.0](third-party/windows-implement-0.60.2/license-apache-2.0), [license-mit](third-party/windows-implement-0.60.2/license-mit) |
| [windows-interface 0.59.3](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | Tauri | [license-apache-2.0](third-party/windows-interface-0.59.3/license-apache-2.0), [license-mit](third-party/windows-interface-0.59.3/license-mit) |
| [windows-link 0.101.0](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | Tauri | [license-apache-2.0](third-party/windows-link-0.101.0/license-apache-2.0), [license-mit](third-party/windows-link-0.101.0/license-mit) |
| [windows-link 0.2.1](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | both | [license-apache-2.0](third-party/windows-link-0.2.1/license-apache-2.0), [license-mit](third-party/windows-link-0.2.1/license-mit) |
| [windows-numerics 0.3.1](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | Tauri | [license-apache-2.0](third-party/windows-numerics-0.3.1/license-apache-2.0), [license-mit](third-party/windows-numerics-0.3.1/license-mit) |
| [windows-result 0.4.1](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | Tauri | [license-apache-2.0](third-party/windows-result-0.4.1/license-apache-2.0), [license-mit](third-party/windows-result-0.4.1/license-mit) |
| [windows-strings 0.5.1](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | Tauri | [license-apache-2.0](third-party/windows-strings-0.5.1/license-apache-2.0), [license-mit](third-party/windows-strings-0.5.1/license-mit) |
| [windows-sys 0.101.0](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | Tauri | [license-apache-2.0](third-party/windows-sys-0.101.0/license-apache-2.0), [license-mit](third-party/windows-sys-0.101.0/license-mit) |
| [windows-sys 0.61.2](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | both | [license-apache-2.0](third-party/windows-sys-0.61.2/license-apache-2.0), [license-mit](third-party/windows-sys-0.61.2/license-mit) |
| [windows-threading 0.2.1](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | Tauri | [license-apache-2.0](third-party/windows-threading-0.2.1/license-apache-2.0), [license-mit](third-party/windows-threading-0.2.1/license-mit) |
| [windows-version 0.1.7](https://github.com/microsoft/windows-rs) | MIT OR Apache-2.0 | Tauri | [license-apache-2.0](third-party/windows-version-0.1.7/license-apache-2.0), [license-mit](third-party/windows-version-0.1.7/license-mit) |
| [winnow 0.7.15](https://github.com/winnow-rs/winnow) | MIT | both | [LICENSE-MIT](third-party/winnow-0.7.15/LICENSE-MIT) |
| [winnow 1.0.5](https://github.com/winnow-rs/winnow) | MIT | both | [LICENSE-MIT](third-party/winnow-1.0.5/LICENSE-MIT) |
| [writeable 0.6.4](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/writeable-0.6.4/LICENSE) |
| [wry 0.58.2](https://github.com/tauri-apps/wry) | Apache-2.0 OR MIT | Tauri | [LICENSE-APACHE](third-party/wry-0.58.2/LICENSE-APACHE), [LICENSE-MIT](third-party/wry-0.58.2/LICENSE-MIT), [LICENSE.spdx](third-party/wry-0.58.2/LICENSE.spdx) |
| [yansi 1.0.1](https://github.com/SergioBenitez/yansi) | MIT OR Apache-2.0 | both | [LICENSE-APACHE](third-party/yansi-1.0.1/LICENSE-APACHE), [LICENSE-MIT](third-party/yansi-1.0.1/LICENSE-MIT) |
| [yoke 0.8.4](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/yoke-0.8.4/LICENSE) |
| [yoke-derive 0.8.4](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/yoke-derive-0.8.4/LICENSE) |
| [zerofrom 0.1.8](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/zerofrom-0.1.8/LICENSE) |
| [zerofrom-derive 0.1.8](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/zerofrom-derive-0.1.8/LICENSE) |
| [zerotrie 0.2.5](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/zerotrie-0.2.5/LICENSE) |
| [zerovec 0.11.9](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/zerovec-0.11.9/LICENSE) |
| [zerovec-derive 0.11.7](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Tauri | [LICENSE](third-party/zerovec-derive-0.11.7/LICENSE) |
| [zip 2.4.2](https://github.com/zip-rs/zip2.git) | MIT | both | [LICENSE](third-party/zip-2.4.2/LICENSE) |
| [zmij 1.0.23](https://github.com/dtolnay/zmij) | MIT | Tauri | [LICENSE-MIT](third-party/zmij-1.0.23/LICENSE-MIT) |
| [zopfli 0.8.4](https://github.com/zopfli-rs/zopfli) | Apache-2.0 | both | [COPYING](third-party/zopfli-0.8.4/COPYING) |

## Mozilla Public License components

The release ZIP includes the corresponding unmodified MPL-covered source in `third-party/MPL-source/`. Each directory contains the files from the original Cargo source archive. The original archive SHA-256 hashes were checked against the Tauri lockfile before extraction.

- [cssparser 0.38.0](third-party/MPL-source/cssparser-0.38.0/)
- [cssparser-macros 0.7.1](third-party/MPL-source/cssparser-macros-0.7.1/)
- [dtoa-short 0.3.5](third-party/MPL-source/dtoa-short-0.3.5/)
- [option-ext 0.2.0](third-party/MPL-source/option-ext-0.2.0/)
- [selectors 0.41.0](third-party/MPL-source/selectors-0.41.0/)

## Separately installed components

BepInEx 6 IL2CPP and Il2CppInterop are supplied by the user as part of their BepInEx installation; the project references their assemblies with `Private=false`. They are not asserted to be included in this release. Their respective upstream licenses and notices apply to copies obtained or redistributed separately: [BepInEx](https://github.com/BepInEx/BepInEx) and [Il2CppInterop](https://github.com/BepInEx/Il2CppInterop). Microsoft WebView2 Runtime is a separately installed system prerequisite for the Tauri launcher; see its own terms. Nobody and optional mods are separate products.

## License file provenance

Most files come from the locked local Cargo registry. The `alloc-stdlib`, `crc-catalog` and `webview2-com` family license files were retrieved from their upstream repositories at the commits recorded in the crates’ `.cargo_vcs_info.json`; `crc-catalog` files are under its `LICENSES` directory. The `selectors` package does not include a license text; its source headers identify MPL 2.0, and the identical standard MPL 2.0 text was copied from the local `cssparser` package.

