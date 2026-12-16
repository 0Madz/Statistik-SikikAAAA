# Log progres CORE

**Diperbarui:** 2026-12-16 (UTC)
**Fase aktif:** C1 walking skeleton — sebagian terimplementasi, belum diverifikasi oleh compiler.
**Branch saat ini:** `arena/125c99cd-statistik-sikikaaaa` (branch sesi; tidak diubah).
**Master prompt:** disimpan verbatim di `docs/requests/from-core/01-AGEN-1-CORE-mesin-rust.md`; SHA-256 sumber dan salinan workspace sama-sama `48e9ce5685f4dc250273d828ecdfd9af36fdec7ec128d1de531f5b448ff1b42e`.
**GitHub:** commit `0366822` (`core: implement Rust engine foundation`) telah di-push ke `origin/arena/125c99cd-statistik-sikikaaaa`; tidak ada PR/merge yang dijalankan.

## English summary

The repository was initially empty except for `LICENSE`. C0 decisions and a dependency-free five-crate C1 skeleton are now present, with four real statistical calculations (descriptive summary, OLS, Pearson, Spearman) and the full 121-ID catalogue. Rust/Cargo/NDK are unavailable, so the source has only syntax-parser checks; no Cargo tests, UniFFI bindings, or Android alignment proof are claimed. The active Arena branch remains unchanged.

## Audit awal sesi dan repositori

- `git fetch --all` — exit 0; tidak ada keluaran fetch.
- `git status --short --branch` — awalnya bersih pada `arena/125c99cd-statistik-sikikaaaa`.
- `git ls-files` — saat sesi dimulai hanya `LICENSE` yang terlacak; belum ada `docs/progress/core.md`, blocker, atau request sebelumnya.
- `git remote -v` — `origin` mengarah ke `https://github.com/0Madz/Statistik-SikikAAAA.git`.
- `gh auth status` — terautentikasi sebagai `0Madz`; operasi Git memakai HTTPS.
- `gh issue list --state open --search 'label:for:core' --json number,title,labels,state,url` — hasil `[]`.
- `gh repo view 0Madz/Statistik-SikikAAAA --json name,defaultBranchRef,url,isEmpty,licenseInfo,viewerPermission` — repo `Statistik-SikikAAAA`, branch default `main`, lisensi GPL-3.0, izin `ADMIN`.
- Master prompt meminta branch `agent-core/`, tetapi checkout Arena aktif dikunci pada branch sesi ini. Branch tidak diganti atau di-rename.

## Unit kerja yang sudah dibuat

1. **Dokumentasi C0:** keputusan arsitektur dan audit lingkungan dicatat di `docs/adr/CORE-0001-arsitektur.md`; dibuat log progres, blocker, catatan literatur, dan matriks traceability.
2. **Workspace C1:** lima crate wajib dibuat dan arah dependensi lokal disusun di `rust-core/Cargo.toml`: `stat-linalg`, `stat-data`, `stat-engine`, `stat-lang`, `stat-ffi`. Implementasi awal hanya memakai crate workspace dan standard library Rust.
3. **Fondasi numerik:** QR Householder least squares dengan deteksi rank deficiency per skala kolom; statistik deskriptif, kuantil, dan interval Student-t 95%; estimasi OLS, standard error konvensional, statistik t, p-value, interval kepercayaan, R² (terpusat/tak-terpusat sesuai opsi konstanta), dan adjusted R². Pearson dan Spearman memakai pairwise deletion, average ranks untuk ties, serta p-value Student-t (aproksimasi t untuk Spearman).
4. **Registri dan status jujur:** `stat-engine/src/catalog.rs` berisi 121 ID dari A.8. Empat metode memiliki kalkulasi nyata (`general.descriptives.summary`, `general.reg.ols`, `general.corr.pearson`, `general.corr.spearman`); 117 lainnya berstatus `planned`. Permintaan untuk metode `planned` menghasilkan `E_METHOD_NOT_IMPLEMENTED`.
5. **Fondasi data/bridge:** sample deterministik untuk empat ID wajib; impor/ekspor CSV/TSV; paginasi baris; profil kolom; rename/drop/edit/measure/value-label/sort dengan undo/redo; validasi JSON; batas Job/poll/cancel latar; subset skrip Stata/SPSS/EViews (rinciannya di `docs/literature/stat-lang.md`); ekspor CSV/HTML/LaTeX `booktabs`. `stat-ffi/build.rs` mengisi `git_sha` dari env atau `git rev-parse`, dengan fallback `unknown` untuk source archive.
6. **Penundaan eksplisit:** parser Parquet/SAV/Zsav/DTA/WF1/SPLSM, persistensi ZIP/Parquet `.sforge`, transformasi lanjutan, metode statistik selain summary, OLS, Pearson, dan Spearman, serta binding UniFFI penuh belum diwakili sebagai fitur yang berhasil. Jalur yang belum tersedia mengembalikan error eksplisit.
7. **Konfigurasi alignment Android:** `rust-core/.cargo/config.toml` memuat `-Wl,-z,max-page-size=16384` untuk `aarch64-linux-android`; binary Android belum dibangun, sehingga alignment belum terbukti.
8. **Pemeriksaan sintaks saja:** paket Python sementara `tree-sitter` dan `tree-sitter-rust` dipasang di luar repo dari package index yang diizinkan; parser dijalankan pada setiap `rust-core/**/*.rs`. Keluaran nyata setelah perubahan terbaru: `parsed 11 Rust files; syntax errors: 0`, exit 0. Ini **bukan** type-check atau eksekusi kode.
9. **Koreksi hasil review source:** perbaiki urutan snapshot undo/redo agar menyimpan keadaan pasca-mutasi, tambah tes redo dan pemotongan cabang; perbaiki tes JSON malformed yang sebelumnya mengulang assertion surrogate alih-alih memeriksa input loop. Tambah Pearson/Spearman dan tes campuran skala QR/no-intercept R². Semua ini baru ditinjau/diparse secara sintaks; tes Rust tetap belum dijalankan.
10. **Simpan di GitHub:** `git commit -m "core: implement Rust engine foundation"` menghasilkan commit `0366822` (26 files changed, 5,627 insertions); `git push origin arena/125c99cd-statistik-sikikaaaa` exit 0 dan membuat branch remote. Tidak ada PR atau merge.

## Verifikasi yang belum dilakukan

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, dan `cargo test --workspace` belum dijalankan: `rustc`, `cargo`, dan `rustup` tidak tersedia (`command not found`). Cache Cargo juga tidak ada.
- NDK/`cargo-ndk` tidak terpasang; belum ada `.so` arm64, laporan segmen `readelf`, binding JNI/UniFFI, ataupun tes konsumsi Kotlin.
- R, SciPy, fixture oracle, atau dataset NIST StRD tidak tersedia. Assertion nilai yang ditulis saat ini menggunakan contoh hitung tangan saja.
- proptest/fuzzing, benchmark performa, ASan, dan `cargo deny` belum dijalankan.
- Pemeriksaan registry: GitHub API menampilkan tag UniFFI upstream hingga `v0.33.0`; endpoint `releases/latest` mengembalikan HTTP 404. Karena Cargo/crates.io tidak tersedia di sandbox ini, versi crate tidak ditambahkan dan tidak diklaim telah diverifikasi dari registry.
- Riset Crossref/OpenAlex/jurnal untuk C3–C5 belum dimulai; tidak ada DOI yang diklaim terverifikasi.

## Pekerjaan berikutnya

1. Jika toolchain Rust/lingkungan build Android dapat dijalankan di host yang tersedia, jalankan format, type-check, Clippy, tes unit, dan perbaiki semua temuan aktual; di sandbox ini gerbang tersebut masih tidak dapat dijalankan.
2. Verifikasi dan integrasikan UniFFI, kemudian lengkapi/uji seluruh kontrak A.7.1 yang dikonsumsi Kotlin.
3. Selesaikan format data/transformasi/sample C2; implementasikan metode umum lain dan tes NIST/oracle independen sebelum maju ke C3–C7.
4. Tetap bekerja di jalur CORE dan branch Arena saat ini; push tiap unit koheren setelah gerbang lokal benar-benar dijalankan.

Lihat `docs/blockers/core.md` untuk percobaan workaround dan `docs/progress/core-traceability.md` untuk audit gap dua putaran.
