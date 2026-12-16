# Blocker CORE

**Diperbarui:** 2026-12-16 (UTC). Ini adalah blocker untuk verifikasi/integrasi, bukan klaim bahwa misi CORE telah selesai.

## English summary

Rust/Cargo/Android tools are missing, and crates.io cannot be reached from this sandbox. Therefore Cargo gates, real UniFFI generation, Android 16 KB verification, and C2–C7 deliverables remain open. The implemented subset and attempted workarounds are documented below; no completion claim is made.

## B-CORE-001 — Toolchain Rust/Android tidak tersedia di sandbox

- **Pekerjaan yang terhalang:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, build Android `aarch64-linux-android`, inspeksi ELF 16 KB, pemeriksaan performa/ASan, dan pembuatan binding Kotlin UniFFI yang sesungguhnya.
- **Bukti dan alternatif yang telah dicoba:**
  1. `command -v rustc`, `rustc --version`, `command -v cargo`, `cargo --version` → `rustc: command not found`, `cargo: command not found`.
  2. `rustup target list --installed` → `rustup: command not found`; `cargo-ndk` dan `ndk-build` juga tidak tersedia.
  3. `find "$HOME/.cargo/registry/src" ...` → tidak ada cache source crate lokal.
  4. `dpkg-query -W rustc cargo`, `apt-cache policy rustc cargo`, dan pencarian di `/usr/local`, `/opt`, `~/.cargo` → tidak ada paket atau toolchain terpasang.
  5. Parser Rust Tree-sitter sementara dari package index Python yang diizinkan dapat memeriksa sintaks, tetapi bukan pengganti type-check, rustfmt, Clippy, atau tes.
  6. Registry npm yang diizinkan ditelusuri untuk alternatif Rust; paket `@ai-ecoverse/wasi-rustc`/`wasi-cargo` ternyata menargetkan WASI dan memerlukan runtime SLICC. Tidak ada runtime WASI lokal (`wasmtime`, `wasmer`, `wasm3`, `wasmedge`) untuk menjalankannya, sehingga paket itu bukan toolchain Cargo host/Android yang dapat dipakai di sini.
- **Mitigasi saat ini:** source dibuat tanpa dependensi eksternal dan pemeriksaan sintaks Tree-sitter dijalankan. Tidak ada perintah Cargo yang dilaporkan lulus. `rust-core/.cargo/config.toml` memuat flag 16 KB yang diminta, tetapi alignment binary belum terverifikasi.
- **Penyelesaian berikutnya:** sediakan toolchain Rust dan NDK Android di lingkungan build; jalankan seluruh gerbang B.8 dan perbaiki setiap kegagalan compiler/tes sebelum menyatakan C1 terverifikasi.

## B-CORE-002 — Verifikasi registry/build UniFFI belum tersedia

- **Pekerjaan yang terhalang:** facade Rust belum menjadi API UniFFI yang dihasilkan, dan binding Kotlin atau pemetaan object/error UniFFI tidak diklaim ada.
- **Bukti dan alternatif yang telah dicoba:** Cargo dan cache crate lokal tidak ada; allowlist jaringan sandbox tidak mencakup crates.io. GitHub API menunjukkan repo upstream `mozilla/uniffi-rs` dan tag sampai `v0.33.0`; manifest workspace pada tag tersebut dapat dibaca. `gh api repos/mozilla/uniffi-rs/releases/latest` mengembalikan HTTP 404; tag/source manifest Git bukan verifikasi crates.io yang diminta master prompt.
- **Mitigasi saat ini:** versi UniFFI tidak ditebak atau dipin. Facade mendukung entry point Rust dan C ABI kecil untuk info/katalog saja; itu bukan pengganti UniFFI A.7.1.
- **Penyelesaian berikutnya:** verifikasi crate terbitan dan lisensi transitif dari build host yang dapat mengakses crates.io, pilih versi kompatibel, tambahkan proc-macro, hasilkan binding, lalu jalankan tes kontrak Rust/Kotlin.

## B-CORE-003 — C2–C7 masih merupakan pekerjaan terbuka

- **Pekerjaan tersisa:** I/O Parquet/SAV/Zsav/DTA/WF1/SPLSM dan `.sforge`; semantik transformasi/type-guard lengkap; 117 metode statistik selain empat yang terimplementasi; riset literatur terverifikasi untuk C3–C5; pembandingan NIST/oracle; suite property/fuzz/benchmark; dan bukti delivery Android lengkap.
- **Bukti:** katalog memuat seluruh 121 ID prompt; empat kalkulasi yang dieksekusi saat ini ialah `general.descriptives.summary`, `general.reg.ols`, `general.corr.pearson`, dan `general.corr.spearman`. Metode lain eksplisit berstatus `planned` dan mengembalikan `E_METHOD_NOT_IMPLEMENTED`. CSV/TSV serta beberapa edit dataset tersedia; format/operasi yang belum ada mengembalikan error jujur, bukan output rekaan.
- **Mitigasi saat ini:** lihat `docs/progress/core.md` dan `docs/progress/core-traceability.md`. Tidak ada klaim bahwa DoD penuh telah selesai.
