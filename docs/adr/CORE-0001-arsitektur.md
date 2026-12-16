# CORE-0001 — Arsitektur mesin Rust dan keputusan awal

- **Status:** diterima untuk fondasi C0; keputusan yang bergantung pada build masih sementara.
- **Tanggal:** 2026-12-16 (UTC).
- **Konteks:** checkout awal hanya berisi `LICENSE`; branch yang disediakan Arena adalah `arena/125c99cd-statistik-sikikaaaa`. Master prompt meminta workspace Rust lima-crate, inti statistik Pure Rust, UniFFI, dan build Android arm64 dengan page alignment 16 KB.

## Keputusan

1. **Workspace:** gunakan lima crate yang diwajibkan—`stat-linalg`, `stat-data`, `stat-engine`, `stat-lang`, dan `stat-ffi`—di bawah `rust-core/`. Arah dependensi satu arah: data/linalg → engine → lang/ffi; tidak ada dependensi balik.
2. **Aljabar linear awal:** implementasikan QR Householder dan pemeriksaan rank per skala kolom dengan Rust standar terlebih dahulu. Ini menghindari Fortran/C dan dependensi yang belum dapat diverifikasi. QR harus menolak desain rank-deficient secara eksplisit, bukan mengembalikan koefisien yang tampak valid. Klaim performa/NEON belum dibuat dan wajib diukur sebelum dianggap selesai.
3. **Mesin data awal:** pilih parser CSV/TSV Pure Rust yang kecil daripada Polars pada fondasi C1; dependensi besar dan format biner (Parquet, SAV/Zsav, DTA) baru boleh ditambahkan setelah crate, lisensi, ukuran Android, dan kompilasinya diverifikasi. Pilihan ini mengikuti alternatif parser Pure Rust di B.4, bukan klaim bahwa seluruh format sudah didukung.
4. **Dependensi:** fondasi awal memakai standard library saja. Sandbox tidak memiliki `rustc`, `cargo`, cache crates, atau koneksi ke crates.io dalam daftar host yang diizinkan. Oleh sebab itu versi crate UniFFI/Polars belum dapat diperiksa dari registry yang diwajibkan prompt; versi tidak ditebak. Ini menunda binding UniFFI nyata, bukan mengubah kontrak A.7.1. Rust facade sementara tidak boleh dipasarkan sebagai binding JNI/UniFFI.
5. **JSON:** jika diperlukan sebelum crate JSON dapat diverifikasi, gunakan modul JSON internal yang kecil, memiliki parser/serializer eksplisit dan tes adversarial; jangan menerima input JSON rusak sebagai nilai kosong.
6. **16 KB page size:** simpan linker flag khusus target `aarch64-linux-android` pada `rust-core/.cargo/config.toml` sesuai kontrak (`-Wl,-z,max-page-size=16384`). Kepatuhan belum terbukti sampai build Android nyata dan `readelf -l` dijalankan; tidak mengklaim lolos hanya karena flag ada.
7. **Lisensi:** repositori menyediakan `LICENSE` GPL-3.0. Fondasi zero-dependency tidak menambah lisensi transitif, tetapi audit lisensi APK/kompatibilitas distribusi belum bisa dinyatakan selesai. Jangan menautkan R, Python, PSPP, SMILE, atau pustaka GPL/AGPL/LGPL ke APK.
8. **Kontrak bridge:** A.7 v1 dan seluruh ID A.8 diperlakukan sebagai stabil. Metode tanpa implementasi harus tetap berstatus `planned` dan menghasilkan `E_METHOD_NOT_IMPLEMENTED`, tidak boleh menghasilkan angka tiruan.
9. **Unsafe FFI:** satu blok `unsafe` terisolasi pada `stat-ffi::statforge_string_free` hanya mengembalikan kepemilikan pointer yang sebelumnya diberikan oleh `CString::into_raw`; kontrak pointer/null/double-free didokumentasikan di safety comment fungsi. Tidak ada unsafe pada mesin statistik/data. Ini C ABI minimal untuk mengambil info/katalog, bukan UniFFI.
10. **Build metadata:** `stat-ffi/build.rs` memakai `GIT_SHA` bila disediakan, selain itu mencoba `git rev-parse HEAD`; pada source archive tanpa Git hasilnya jujur `unknown`. Perintah build ini belum dijalankan.
11. **Branch:** sesi dikunci pada branch Arena yang tersedia. Instruksi master prompt yang meminta prefix `agent-core/` tidak dapat diterapkan tanpa melanggar batas branch sesi; semua perubahan tetap dibatasi pada wilayah CORE yang diizinkan.

## Bukti audit awal

- `git fetch --all` — berhasil, tanpa perubahan remote.
- `git status --short --branch` — branch `arena/125c99cd-statistik-sikikaaaa`, awalnya bersih.
- `git ls-files` — hanya `LICENSE`.
- `gh issue list --state open --search 'label:for:core' --json number,title,labels,state,url` — `[]`.
- `rustc --version`, `cargo --version`, `rustup target list --installed` — perintah tidak tersedia.
- `cargo-ndk`, `ndk-build`, `R` — tidak tersedia.
- `find "$HOME/.cargo/registry/src" ...` — tidak menemukan cache crate.
- `gh api repos/mozilla/uniffi-rs/releases/latest` — HTTP 404; `gh api repos/mozilla/uniffi-rs/tags` menampilkan tag terbaru `v0.33.0`, dan manifest workspace pada tag tersebut dapat dibaca lewat GitHub API. Ini bukan pemeriksaan crates.io sebagaimana disyaratkan prompt; tidak ada versi crate yang dipin.
- `dpkg-query`/`apt-cache policy` dan pencarian `/usr/local`, `/opt`, `~/.cargo` — tidak menemukan paket atau toolchain Rust lokal.

## Risiko dan tindak lanjut

- **Keras:** tanpa compiler/test runner Rust, semua hasil Rust hanya dapat ditulis dan ditinjau secara statis; `fmt`, `clippy`, `test`, target Android, sanitizer, benchmark, dan `readelf` belum dapat dijalankan. Upaya alternatif yang telah dicoba: cek binary di PATH, cek rustup dan target, cek cache cargo, cek paket dpkg/apt, pencarian lokasi toolchain, dan telusur registry npm. Paket Rust yang ditemukan hanya dikompilasi untuk WASI/SLICC; runtime yang diperlukan tidak terpasang, sehingga tidak dapat menggantikan compiler host/Android. Tidak ada toolchain yang dapat dipakai di sandbox.
- **Keras:** versi dependensi/UniFFI dari registry dan jurnal/API yang disebut B.7 belum dapat diverifikasi pada host jaringan yang diizinkan. Jangan mengarang nomor versi atau DOI. Riset metode C3–C5 belum dimulai.
- **Berikutnya:** selesaikan fondasi C1 dalam batas statis yang dapat dipertanggungjawabkan, catat keterbatasan eksplisit, lalu lanjutkan setelah toolchain tersedia. Tidak boleh menandai DoD sebagai terpenuhi tanpa bukti perintah nyata.
