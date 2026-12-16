# Hambatan PLATFORM

## Status saat audit 2026-12-16

Repositori awal belum memiliki `rust-core/`, `android-app/`, `Cargo.lock`, Gradle wrapper/properti, R, katalog metode, atau APK. Hanya `LICENSE` yang ada sebelum fondasi platform dibuat.

### Dampak dan upaya aman

1. **Build stack/cache/bridge dan audit dependency:** job Rust/Android, pemilihan versi UniFFI/JNA/AGP, serta `cargo deny check` belum dapat dijalankan tanpa Cargo/Gradle project dan lockfiles. Fallback: `deny.toml` ditetapkan dari Charter dan diuji secara struktural; audit dependency nyata diaktifkan saat manifest/lockfiles muncul.
2. **Oracle dan harness:** tidak ada mesin yang bisa dibandingkan dan executable R tidak terpasang. Tindakan: jangan mengarang keluaran; tambahkan skema/protokol dahulu, implementasikan fixture/harness ketika CORE mempublikasikan metode implemented.
3. **APK nyata, E2E, performa, audit APK:** tidak ada Gradle/NDK/APK/emulator. Verifier alignment kini punya tes regresi ELF/APK fixture di CI, tetapi kelulusan itu bukan bukti alignment `.so` StatForge.
4. **PR khusus branch agen:** sesi ini menetapkan branch aktif `arena/32cd5bad-statistik-sikikaaaa` dan melarang pindah branch. Karena itu tidak dibuat branch `agent-platform/*`; pekerjaan tetap pada branch sesi.

### Verifikasi actionlint

- `command -v actionlint`: binary tidak tersedia.
- GitHub API `repos/rhysd/actionlint/releases/latest` menyatakan rilis `v1.7.12`; metadata aset berhasil dibaca.
- Unduhan arsip resmi rilis gagal saat TLS diarahkan ke `release-assets.githubusercontent.com`, host yang tidak tersedia bagi sandbox. Tidak mengulang URL yang sama atau mengklaim actionlint lulus.
- Fallback yang benar-benar dijalankan: PyYAML 6.0.5 mem-parse workflow lokal; `scripts/validate_workflows.py` juga mengecek struktur workflow. CI mengulang parser ini dengan versi paket yang dipatok.

### Amendment `dataset_apply` — kontrak selesai, runtime terhalang

Issue [#3](https://github.com/0Madz/Statistik-SikikAAAA/issues/3) dari APP diformalkan sesuai Charter A.10 dengan label `for:core`, `for:app`, `for:platform`, kemudian dipenuhi dan ditutup melalui PR #4. Schema dan 13 contoh kini ada di `contracts/v1/`; revision/atomicity ditentukan di ADR PLATFORM-0002. Penutupan issue hanya mencakup definisi kontrak. Implementasi dan tes transaksi/revision tetap memerlukan source CORE, yang belum tersedia; tidak ada klaim engine mendukung operasi itu.

### Amendment response history/profile — kontrak selesai, runtime menunggu CORE

Issue [#8](https://github.com/0Madz/Statistik-SikikAAAA/issues/8) diformalkan sebagai amendment A.10 dan ditutup setelah schema/examples merged via PR #11/#12. Issue [#14](https://github.com/0Madz/Statistik-SikikAAAA/issues/14) meminta CORE mengimplementasikan response runtime, revision/snapshot guarantees, statistik/bin deterministik, dan validasi output nyata terhadap schema. Repo masih belum memiliki source CORE, sehingga tidak ada implementasi yang dapat diuji di sisi PLATFORM.

### Oracle-ready method catalog — menunggu CORE

Issue [#24](https://github.com/0Madz/Statistik-SikikAAAA/issues/24) meminta implementasi/ekspor katalog `list_methods()` sesuai Charter, termasuk slot dan opsi nyata untuk metode awal. Ini prasyarat agar PLATFORM tidak mengarang bentuk `request.roles/options` saat membuat fixture R. Skrip `scripts/count_methods.py` siap memakai katalog ketika tersedia; hingga itu, hitungan metode dan oracle fixtures yang memerlukan method contract spesifik tetap belum tersedia.

Native `R`/`Rscript` tidak terpasang. Sebagai eksperimen lokal saja, package WebR dari npm berhasil menjalankan R 4.3.0 WebAssembly dan `stats::t.test`; ini bukan pengganti native R/CI maupun bukti oracle dibanding runtime StatForge. Belum ada fixture produksi dibuat dari eksperimen ini.
