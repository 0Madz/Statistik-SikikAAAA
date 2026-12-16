# CI: fondasi dan aktivasi bertahap

Saat ini hanya `ci-guard.yml` yang diperlukan, karena repo belum memiliki Cargo, Gradle, atau R. Workflow ringan ini berjalan pada PR ke `main` dan push ke `main`, dengan concurrency per ref; memeriksa YAML menggunakan PyYAML 6.0.5, memeriksa skema Draft 2020-12 dengan jsonschema 4.26.0, menjalankan tes kontrak skema dan guard, memindai secret/ukuran, memeriksa kepemilikan jalur, memvalidasi allowlist `deny.toml` secara struktural, serta mengompilasi ELF fixture untuk menguji alignment 16 KB (termasuk `.so` di APK fixture). Tes kontrak memvalidasi skema/contoh payload, **bukan keluaran mesin nyata**; fixture ELF bukan `.so` StatForge. `cargo deny check` menunggu Cargo workspace/lockfile. Tidak ada cache: belum ada dependensi build yang dapat di-cache.

Actionlint belum dapat dipasang di sandbox: rilis v1.7.12 terverifikasi lewat GitHub API, tetapi pengunduhan asset dialihkan ke `release-assets.githubusercontent.com` yang tidak dapat dijangkau. Validasi YAML dilakukan dengan parser PyYAML; actionlint tidak diklaim telah lulus.

Ketika stack muncul, tambahkan workflow terpisah dan gunakan path filter agar biaya terarah:

- Rust: format, clippy, tes workspace, audit lisensi dan cache Cargo setelah workspace/lockfile ada.
- Android: unit test, lint dan debug build pada PR; release hanya setelah perubahan di `main`; Gradle cache setelah wrapper ada.
- Oracle: hanya setelah R dan harness yang memanggil mesin nyata tersedia.
- Emulator/perf mahal: main terjadwal atau main push, bukan tiap PR.

Semua action eksternal yang ditambahkan harus diverifikasi dari rilis/dokumentasi upstream. `scripts/status.sh` menghitung status metode hanya bila diberi payload katalog nyata melalui `STATFORGE_CATALOG_JSON=/path/to/list-methods.json`; tanpa katalog, ia menyatakan hitungan belum tersedia. Validasi ringan lokal: `python3 scripts/validate_repo.py` dan `python3 scripts/guard_ownership.py --base origin/main --head HEAD`.
