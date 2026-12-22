# Third-Party Notices

Alt-md 本体（自前コード）のライセンスは Apache License 2.0 で、全文は
リポジトリ直下の `LICENSE` にあります。本ファイルは依存クレートの
ライセンスと帰属を記載するものです。

方針（設計 第8節）：依存は MIT、または MIT OR Apache-2.0（MIT 側を選択）
を原則とし、例外は明示登録する。依存のライセンスは `cargo deny check
licenses`（設定は `deny.toml`）で機械検査します。下記の完全な一覧は
`Cargo.lock`（480 パッケージ、全プラットフォーム分を含む）から
2026-12-21 に生成したもので、バージョンと依存関係の正本は `Cargo.lock`
です。

## 許可済みの例外（明示登録）

### rmcp — Apache License 2.0
- 用途: MCP 公式 Rust SDK（MCP サーバー実装）
- ライセンス: Apache-2.0（プロジェクトは MIT から Apache-2.0 へ移行中、
  新規コードは Apache-2.0）
- 承認: プロジェクトオーナーの決定により使用許可済み（2026-12-21）
- Copyright: Model Context Protocol project contributors
- ライセンス全文: https://www.apache.org/licenses/LICENSE-2.0
  （配布時には全文を同梱すること）

なお実測では、egui / winit 系のスタックにも Apache-2.0 のみのクレート
（winit、glutin、ab_glyph 等）が含まれており、Apache-2.0 を rmcp の
連鎖だけに限定することはできません。`deny.toml` のコメントにもその
旨を明記しています。

## 直接依存

| クレート | バージョン | ライセンス表記 | 用途 |
|---|---|---|---|
| eframe / egui / egui_extras | 0.38.1 | MIT OR Apache-2.0（MIT選択） | GUI 土台・表グリッド |
| pulldown-cmark | 0.13.6 | MIT | Markdown パーサ（ブロック索引・HTML 化） |
| rmcp | 3.16.0 | Apache-2.0（許可済み例外） | MCP 公式 Rust SDK |
| tokio | 1.55.0 | MIT | 非同期ランタイム |
| serde / serde_json | 1.0.230 / 1.0.157 | MIT OR Apache-2.0（MIT選択） | シリアライズ / JSON |
| schemars | 1.2.3 | MIT | MCP ツール引数の JSON Schema 生成 |
| anyhow | 1.0.105 | MIT OR Apache-2.0（MIT選択） | エラー処理 |
| rfd | 0.15.4 | MIT | ファイルダイアログ（開く／名前を付けて保存） |
| winreg | 0.55.0 | MIT | ファイル関連付け登録（HKCU、Windows ターゲットのみ） |

## 特記事項

- `epaint_default_fonts`（egui の既定フォント同梱）は
  `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0`。フォント分の
  ライセンス条件が付くため、配布時には OFL-1.1 と Ubuntu Font Licence
  の扱いを確認すること。
- `self_cell` は `Apache-2.0 OR GPL-2.0-only` のデュアル表記で、
  Apache-2.0 側を選択する（GPL は採用しない）。
- `r-efi` は `MIT OR Apache-2.0 OR LGPL-2.1-or-later` で、MIT 側を選択する。
- ICU データ系（`icu_*_data` 等）と unicode データ表は Unicode-3.0。

## 全依存のライセンス表記一覧（Cargo.lock から生成）

### `MIT OR Apache-2.0` (216 crates)
accesskit 0.25.2, accesskit_atspi_common 0.21.2, accesskit_consumer 0.39.3, accesskit_ios 0.3.0, accesskit_macos 0.27.3, accesskit_unix 0.24.2, accesskit_windows 0.35.3, ahash 0.8.17, allocator-api2 0.2.22, android-activity 0.6.2, android_system_properties 0.1.7, anyhow 1.0.105, arboard 3.7.0, arrayvec 0.7.9, as-raw-xcb-connection 1.0.1, ash 0.38.0+1.3.281, async-broadcast 0.7.2, async-recursion 1.2.0, async-trait 0.1.92, base64 0.23.1, bitflags 2.13.2, block-buffer 0.12.3, bumpalo 3.20.4, cc 1.15.0, cfg-if 1.0.5, chrono 0.4.46, core-foundation 0.9.4, core-foundation-sys 0.8.7, core-graphics 0.23.2, core-graphics-types 0.1.3, cpufeatures 0.3.2, crc32fast 1.5.6, crossbeam-utils 0.8.23, crypto-common 0.2.2, digest 0.11.3, displaydoc 0.2.7, document-features 0.2.12, dyn-clone 1.0.20, ecolor 0.38.1, eframe 0.38.1, egui 0.38.1, egui-wgpu 0.38.1, egui-winit 0.38.1, egui_extras 0.38.1, egui_glow 0.38.1, egui_system_font_provider 0.38.1, either 1.19.0, emath 0.38.1, enum-map 3.1.0, enum-map-derive 1.0.1, enumflags2 0.7.12, enumflags2_derive 0.7.12, epaint 0.38.1, errno 0.3.15, euclid 0.22.14, fdeflate 0.3.7, find-msvc-tools 0.1.18, fixedbitset 0.5.9, flate2 1.1.11, font-types 0.12.7, form_urlencoded 1.2.3, futures 0.3.34, futures-channel 0.3.34, futures-core 0.3.34, futures-executor 0.3.34, futures-io 0.3.34, futures-macro 0.3.34, futures-sink 0.3.34, futures-task 0.3.34, futures-util 0.3.34, getopts 0.2.24, getrandom 0.4.4, gpu-allocator 0.28.0, half 2.7.1, hashbrown 0.15.5, hashbrown 0.16.1, hashbrown 0.17.2, hermit-abi 0.5.3, hex 0.4.3, hybrid-array 0.4.16, idna 1.1.0, image 0.25.10, itertools 0.15.0, itoa 1.0.19, jni 0.22.5, jni-macros 0.22.5, jni-sys 0.3.1, jni-sys 0.4.1, jni-sys-macros 0.4.1, jobserver 0.1.36, js-sys 0.3.107, libc 0.2.192, litrs 1.1.0, lock_api 0.4.14, log 0.4.35, memmap2 0.9.12, mime 0.3.18, naga 30.0.2, naga-types 30.0.2, ndk 0.9.0, ndk-context 0.1.1, ndk-sys 0.6.0+11769913, num-traits 0.2.19, once_cell 1.21.4, ordered-stream 0.2.1, parking_lot 0.12.5, parking_lot_core 0.9.12, pastey 0.2.3, percent-encoding 2.3.2, petgraph 0.8.3, piper 0.2.5, pkg-config 0.3.34, png 0.18.1, poll-promise 0.3.0, pollster 1.0.3, polycool 0.4.0, presser 0.3.1, proc-macro-crate 3.5.0, proc-macro2 1.0.107, profiling 1.0.18, quote 1.0.47, rand 0.8.8, rand_core 0.6.4, range-alloc 0.1.5, raw-window-metal 1.1.0, read-fonts 0.46.0, ref-cast 1.0.27, ref-cast-impl 1.0.27, renderdoc-sys 1.1.0, roxmltree 0.21.3, rustc_version 0.4.1, rustversion 1.0.23, scopeguard 1.2.0, semver 1.0.28, serde 1.0.230, serde_core 1.0.230, serde_derive 1.0.230, serde_derive_internals 0.30.0, serde_json 1.0.157, serde_repr 0.1.21, sha2 0.11.3, shlex 2.0.1, signal-hook-registry 1.4.9, simdutf8 0.1.5, siphasher 1.0.5, skrifa 0.49.0, smallvec 1.16.7, smol_str 0.2.2, socket2 0.6.7, stable_deref_trait 1.2.1, static_assertions 1.1.0, syn 2.0.119, syn 3.0.10, sys-locale 0.3.2, tempfile 3.27.0, thiserror 1.0.69, thiserror 2.0.21, thiserror-impl 1.0.69, thiserror-impl 2.0.21, toml_datetime 1.1.3+spec-1.1.0, toml_edit 0.25.22+spec-1.1.0, toml_parser 1.1.7+spec-1.1.0, ttf-parser 0.25.1, typenum 1.20.1, unicase 2.10.0, unicode-script 0.5.9, unicode-segmentation 1.14.0, unicode-width 0.2.3, url 2.5.9, wasm-bindgen 0.2.130, wasm-bindgen-futures 0.4.80, wasm-bindgen-macro 0.2.130, wasm-bindgen-macro-support 0.2.130, wasm-bindgen-shared 0.2.130, web-sys 0.3.107, web-time 1.1.0, webbrowser 1.2.8, weezl 0.1.12, wgpu 30.0.2, wgpu-core 30.0.2, wgpu-core-deps-apple 30.0.2, wgpu-core-deps-emscripten 30.0.2, wgpu-core-deps-wasm 30.0.2, wgpu-core-deps-windows-linux-android 30.0.2, wgpu-hal 30.0.2, wgpu-naga-bridge 30.0.2, wgpu-types 30.0.2, windows 0.62.2, windows-collections 0.3.2, windows-core 0.62.2, windows-future 0.3.2, windows-implement 0.60.2, windows-interface 0.59.3, windows-link 0.100.0, windows-link 0.101.0, windows-link 0.2.1, windows-numerics 0.3.1, windows-result 0.4.1, windows-strings 0.5.1, windows-sys 0.101.0, windows-sys 0.52.0, windows-sys 0.59.0, windows-sys 0.61.2, windows-targets 0.52.6, windows-threading 0.2.1, windows_aarch64_gnullvm 0.52.6, windows_aarch64_msvc 0.52.6, windows_i686_gnu 0.52.6, windows_i686_gnullvm 0.52.6, windows_i686_msvc 0.52.6, windows_x86_64_gnu 0.52.6, windows_x86_64_gnullvm 0.52.6, windows_x86_64_msvc 0.52.6, wl-clipboard-rs 0.9.5, x11rb 0.13.2, x11rb-protocol 0.13.2

### `MIT` (108 crates)
block2 0.5.1, block2 0.6.2, bytes 1.12.2, calloop 0.13.0, calloop 0.14.5, calloop-wayland-source 0.3.0, calloop-wayland-source 0.4.2, cfg_aliases 0.2.2, crunchy 0.2.4, darling 0.24.1, darling_core 0.24.1, darling_macro 0.24.1, dispatch 0.2.0, dlib 0.5.3, endi 1.1.1, fax 0.2.7, glutin-winit 0.5.0, harfrust 0.15.0, libm 0.2.16, libredox 0.1.25, memoffset 0.9.1, mime_guess2 2.3.1, mio 1.2.6, nom 8.0.0, objc-sys 0.3.5, objc2 0.5.3, objc2 0.6.5, objc2-app-kit 0.2.2, objc2-cloud-kit 0.2.2, objc2-contacts 0.2.2, objc2-core-data 0.2.2, objc2-core-image 0.2.2, objc2-core-location 0.2.2, objc2-encode 4.1.0, objc2-foundation 0.2.2, objc2-foundation 0.3.2, objc2-link-presentation 0.2.2, objc2-metal 0.2.2, objc2-quartz-core 0.2.2, objc2-symbols 0.2.2, objc2-ui-kit 0.2.2, objc2-uniform-type-identifiers 0.2.2, objc2-user-notifications 0.2.2, orbclient 0.3.55, ordered-float 5.5.1, os_pipe 1.2.4, phf 0.11.3, phf 0.14.0, phf_generator 0.11.3, phf_generator 0.14.0, phf_macros 0.11.3, phf_macros 0.14.0, phf_shared 0.11.3, phf_shared 0.14.0, pulldown-cmark 0.13.6, pulldown-cmark-escape 0.11.0, quick-xml 0.41.0, redox_syscall 0.4.1, redox_syscall 0.5.18, redox_syscall 0.9.5, schemars 1.2.3, schemars_derive 1.2.3, sctk-adwaita 0.10.1, simd-adler32 0.3.10, slab 0.4.12, smithay-client-toolkit 0.19.2, smithay-client-toolkit 0.20.0, smithay-clipboard 0.7.3, strict-num 0.1.1, strsim 0.11.1, synstructure 0.14.0, tiff 0.11.3, tokio 1.55.0, tokio-macros 2.7.2, tokio-util 0.7.20, tracing 0.1.45, tracing-attributes 0.1.32, tracing-core 0.1.37, tree_magic_mini 3.2.2, uds_windows 1.2.1, wayland-backend 0.3.17, wayland-client 0.31.15, wayland-csd-frame 0.3.0, wayland-cursor 0.31.14, wayland-protocols 0.32.13, wayland-protocols-experimental 20250721.0.1, wayland-protocols-misc 0.3.12, wayland-protocols-plasma 0.3.12, wayland-protocols-wlr 0.3.12, wayland-scanner 0.31.11, wayland-sys 0.31.11, winnow 1.0.5, winreg 0.55.0, x11-dl 2.21.0, xcursor 0.3.12, xkbcommon-dl 0.4.2, xml-rs 0.8.29, yeslogic-fontconfig-sys 6.0.2, zbus 5.19.0, zbus-lockstep 0.5.2, zbus-lockstep-macros 0.5.2, zbus_macros 5.19.0, zbus_names 4.3.5, zbus_xml 5.2.1, zcheapstr 1.4.0, zmij 1.0.23, zvariant 5.15.1, zvariant_derive 5.15.1, zvariant_utils 4.2.0

### `Apache-2.0 OR MIT` (48 crates)
async-channel 2.5.0, async-executor 1.14.1, async-io 2.7.0, async-lock 3.5.0, async-process 2.6.0, async-signal 0.2.15, async-task 4.8.0, atomic-waker 1.1.2, atspi 0.29.0, atspi-common 0.13.0, atspi-proxies 0.13.0, autocfg 1.5.2, bit-set 0.10.0, bit-vec 0.9.1, blocking 1.7.0, color 0.3.3, concurrent-queue 2.5.0, const-oid 0.10.3, equivalent 1.0.3, event-listener 5.4.2, event-listener-strategy 0.5.4, fastrand 2.5.0, fearless_simd 1.3.0, fearless_simd_macros 0.1.0, fontique 0.13.0, futures-lite 2.7.0, glifo 0.5.0, idna_adapter 1.2.2, indexmap 2.15.0, kurbo 0.13.2, linebender_resource_handle 0.1.1, nohash-hasher 0.2.0, parking 2.2.1, parlance 0.1.2, peniko 0.6.1, pin-project 1.2.0, pin-project-internal 1.2.0, pin-project-lite 0.2.19, polling 3.12.0, portable-atomic 1.15.0, portable-atomic-util 0.2.8, rustc-hash 2.1.5, simd_cesu8 1.2.1, utf8_iter 1.1.0, utf_types 1.0.0, uuid 1.29.3, vello_common 0.4.0, vello_cpu 0.4.0

### `Unicode-3.0` (18 crates)
icu_collections 2.4.0, icu_locale_core 2.4.0, icu_normalizer 2.4.0, icu_normalizer_data 2.4.0, icu_properties 2.4.0, icu_properties_data 2.4.0, icu_provider 2.4.0, litemap 0.8.3, potential_utf 0.1.6, tinystr 0.8.5, writeable 0.6.4, yoke 0.8.4, yoke-derive 0.8.4, zerofrom 0.1.8, zerofrom-derive 0.1.8, zerotrie 0.2.5, zerovec 0.11.9, zerovec-derive 0.11.7

### `Apache-2.0` (17 crates)
ab_glyph 0.2.33, ab_glyph_rasterizer 0.1.10, accesskit_winit 0.34.3, codespan-reporting 0.13.1, gethostname 1.1.0, gl_generator 0.14.0, glutin 0.32.3, glutin_egl_sys 0.7.1, glutin_glx_sys 0.6.1, glutin_wgl_sys 0.6.1, khronos_api 3.1.0, owned_ttf_parser 0.25.3, rmcp 3.16.0, rmcp-macros 3.16.0, spirv 0.4.0+sdk-1.4.341.0, unicode-general-category 1.1.0, winit 0.30.13

### `MIT/Apache-2.0` (14 crates)
bitflags 1.3.2, downcast-rs 1.2.1, foreign-types 0.5.0, foreign-types-macros 0.2.4, foreign-types-shared 0.3.1, guillotiere 0.7.0, ident_case 1.0.1, khronos-egl 6.0.0, plain 0.2.3, quick-error 2.0.1, scoped-tls 1.0.1, send_wrapper 0.6.0, type-map 0.5.1, version_check 0.9.5

### `Zlib OR Apache-2.0 OR MIT` (12 crates)
bytemuck 1.25.2, bytemuck_derive 1.12.1, dispatch2 0.3.1, objc2-app-kit 0.3.2, objc2-core-foundation 0.3.2, objc2-core-graphics 0.3.2, objc2-core-text 0.3.2, objc2-io-surface 0.3.2, objc2-metal 0.3.2, objc2-quartz-core 0.3.2, objc2-ui-kit 0.3.2, tinyvec 1.13.3

### `Unlicense OR MIT` (7 crates)
byteorder-lite 0.1.0, jiff 1.1.1, jiff-core 1.1.1, jiff-static 1.1.1, memchr 2.8.4, termcolor 1.4.1, winapi-util 0.1.11

### `MIT OR Apache-2.0 OR Zlib` (6 crates)
cursor-icon 1.2.0, glow 0.17.0, raw-window-handle 0.6.2, xkeysym 0.2.1, zune-core 0.5.5, zune-jpeg 0.5.17

### `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` (5 crates)
linux-raw-sys 0.12.1, linux-raw-sys 0.4.15, rustix 0.38.44, rustix 1.1.6, wasi 0.11.1+wasi-snapshot-preview1

### `Zlib` (4 crates)
foldhash 0.1.5, foldhash 0.2.0, slotmap 1.1.1, zlib-rs 0.6.10

### `(MIT OR Apache-2.0) AND Unicode-3.0` (3 crates)
unicode-ident 1.0.27, unicode-normalization 0.1.26, unicode-properties 0.1.5

### `BSL-1.0` (2 crates)
clipboard-win 5.5.0, error-code 3.4.0

### `MIT OR Zlib OR Apache-2.0` (2 crates)
miniz_oxide 0.8.9, miniz_oxide 0.9.1

### `BSD-3-Clause OR Apache-2.0` (2 crates)
moxcms 0.8.2, pxfm 0.2.2

### `BSD-3-Clause OR MIT OR Apache-2.0` (2 crates)
num_enum 0.7.6, num_enum_derive 0.7.6

### `BSD-3-Clause` (2 crates)
tiny-skia 0.11.4, tiny-skia-path 0.11.4

### `BSD-2-Clause OR Apache-2.0 OR MIT` (2 crates)
zerocopy 0.8.66, zerocopy-derive 0.8.66

### `0BSD OR MIT OR Apache-2.0` (1 crates)
adler2 2.0.1

### `BSD-2-Clause` (1 crates)
arrayref 0.3.9

### `MIT / Apache-2.0` (1 crates)
cgl 0.3.2

### `Apache-2.0 AND MIT` (1 crates)
dpi 0.1.2

### `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0` (1 crates)
epaint_default_fonts 0.38.1

### `ISC` (1 crates)
libloading 0.8.9

### `MIT OR Apache-2.0 OR LGPL-2.1-or-later` (1 crates)
r-efi 7.2.0

### `Apache-2.0/MIT` (1 crates)
rustc-hash 1.1.0

### `Apache-2.0 OR GPL-2.0-only` (1 crates)
self_cell 1.3.0
