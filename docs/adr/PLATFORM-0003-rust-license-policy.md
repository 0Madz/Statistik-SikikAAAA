# PLATFORM-0003: allowlist dependensi Rust

- **Status:** diterima sebagai kebijakan; `cargo deny check` belum dijalankan karena Cargo workspace belum ada.
- **Tanggal:** 2026-12-16.

## Konteks

Charter A.9 hanya mengizinkan lisensi permisif untuk pustaka yang masuk APK dan melarang GPL/AGPL/LGPL. Belum ada `rust-core/Cargo.toml` atau `Cargo.lock`, sehingga dependency graph belum dapat diaudit dan belum tepat menjalankan `cargo deny`.

## Keputusan

`deny.toml` menetapkan allowlist persis dari Charter: MIT, Apache-2.0, BSD-2/3-Clause, MPL-2.0, BSL-1.0, Zlib, ISC, dan Unicode-3.0. Lisensi lain/unlicensed tidak diizinkan secara default. Audit mencakup dev/build dependencies dan seluruh Cargo features; Git dependencies dan registry yang tidak diizinkan ditolak. Wildcard versi dependency ditolak, duplikasi versi diberi warning.

Sintaks konfigurasi mengacu pada template/dokumentasi upstream cargo-deny 0.22.3 yang diperiksa melalui GitHub. Tes lokal mengurai TOML dengan `tomllib` dan menjaga allowlist sama dengan Charter. Ini **bukan** pengganti `cargo deny check` pada graph nyata.

## Konsekuensi

Begitu CORE menambahkan Cargo workspace, CI Rust harus menjalankan `cargo deny check` bersama `cargo test`. Dependency yang lisensinya tidak terbaca atau tidak masuk allowlist akan gagal dan harus diperiksa satu per satu; tidak ada pengecualian sementara yang otomatis diloloskan.
