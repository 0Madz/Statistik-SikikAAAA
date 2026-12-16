# PLATFORM-0001: strategi CI dan penjaga kepemilikan

- **Status:** diterima untuk fondasi awal; ditinjau kembali ketika stack produk tersedia.
- **Tanggal:** 2026-12-16

## Konteks

Audit awal menemukan repositori hanya berisi `LICENSE` sebelum pekerjaan platform dimulai. `rust-core/`, `android-app/`, workflow, lockfile dan toolchain produk tidak ada. Karena itu pipeline Rust/Gradle, cache, oracle yang membandingkan implementasi nyata, dan rilis APK belum bisa dijalankan atau dikonfigurasi secara bertanggung jawab.

## Keputusan

1. Tambahkan satu workflow ringan untuk validasi kontrak repo dan kepemilikan file. Pemicu PR hanya menuju `main`; pemicu push hanya pada `main`; concurrency membatalkan run lama per ref.
2. Jangan menambah cache untuk Rust, Gradle, atau R sampai teknologi tersebut benar-benar muncul. Hindari job build placeholder yang memberi sinyal hijau palsu.
3. Simpan Charter A persis dari master prompt sebagai sumber kontrak, dan turunkan skema JSON Schema yang diverifikasi lokal.
4. Penjaga memakai peta allowlist JSON-valid-YAML dan membandingkan jalur diff terhadap prefix branch agen. Branch lain tetap bebas. Penjaga diuji lokal dengan kasus allow/deny, bukan PR yang sengaja merusak repo.
5. Tunda implementasi bridge native hingga API APP, crate CORE, serta versi UniFFI/Gradle nyata tersedia. Tidak membuat kode produksi berupa stub.

## Konsekuensi

Fondasi ini bisa diuji tanpa toolchain produk, tetapi belum memenuhi DoD rilis, oracle integrasi, bridge, E2E, atau benchmark. Setiap fase berikutnya harus menambahkan job hanya setelah inputnya tersedia dan memverifikasi versi action/dependensi dari sumber primer.
