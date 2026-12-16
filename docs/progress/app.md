# Progress — AGEN-2 `APP` (StatForge Android)

> Pemilik: AGEN-2 `APP` · Diperbarui setiap unit kerja bermakna (Charter A.3.5).
> **Aturan pelaporan jujur (A.3.6):** "lulus/sukses/teruji" hanya ditulis bila
> perintahnya benar-benar dijalankan dan keluarannya dilihat.

## Fase aktif: A2 — Data Studio (fitur dasar implementasi ditulis; DoD A2 BELUM terpenuhi; A1 build gate tetap terblokir)

### Selesai — A0 Audit sandbox & studi desain (2026-12-16)
- `git fetch --all` ✅ (repo hanya berisi `LICENSE`, commit `aea995c`).
- Audit lingkungan ✅ — bukti nyata:
  - `java: command not found`, `ANDROID_HOME` kosong, tanpa `sdkmanager`/`gradle`.
  - `curl` Maven Central / Google Maven / Gradle services / getartcraft → kosong (diblokir);
    `github.com` → HTTP 200. Detail: `docs/blockers/app.md` B-APP-01.
- Studi referensi B.3 ✅ — bukti: `gh api repos/...` untuk 5 repo GitHub
  (lisensi terverifikasi: compose-samples Apache-2.0, Material-3-Design-Kit
  Apache-2.0, Rhythm GPL-3.0, Orion-Store GPL-3.0; `storytold/storytold` 404,
  org `storytold` ada). getartcraft.com diblokir — dicatat jujur.
- Ditulis: `docs/design/design-language.md`, `docs/design/references/*.md` (6 file),
  `docs/adr/APP-0001-arsitektur-dan-versi.md`, `docs/blockers/app.md`,
  `docs/progress/app-traceability.md` (file ini).
- Master prompt disimpan verbatim sebagai memory:
  `docs/prompts/02-AGEN-2-APP-android-ui.md`
  (sha256 `c8fc1aa1…a69a7`, sama dengan file unggahan — terverifikasi via `sha256sum`).

### A1 — Implementasi awal ditulis (belum lulus gerbang / bukan fase selesai)
- `android-app/`: `settings.gradle.kts` (auto-include modul APP; `engine-bridge`
  kondisional), `build.gradle.kts` (plugin `apply false`), Gradle Wrapper 8.11.1
  (wrapper resmi dari tag GitHub `v8.11.1`; distribusi tidak dapat diunduh di
  sandbox), `gradle.properties` (`statforge.minSdk=26`, compile/target 35 —
  **kandidat, belum terverifikasi**), `gradle/libs.versions.toml` (kandidat —
  lihat ADR APP-0001).
- `engine-api/`: antarmuka `EngineGateway`/`EngineSession`/`EngineJob` persis
  Charter A.7.2 + `EngineException` + `EngineGatewayLoader` (refleksi
  `id.statforge.bridge.NativeEngineGateway`) + model JSON A.7.3
  (kotlinx.serialization; subset yang dipakai walking skeleton) + parser
  katalog A.7.4 + mapper galat manusiawi A.7.6.
- `core-common/`: formatter angka APA 7th (`pValue`, `number`) + tes unit.
- `core-designsystem/`: fondasi tema Material 3 akademik, dynamic color
  Android 12+, pilihan Pure Black AMOLED (parameter tema), tipografi dasar +
  token `tnum`. API khusus Expressive (`MaterialExpressiveTheme`, `MotionScheme`,
  FloatingToolbar, dsb.) **belum dipakai** karena versi Material 3 tak bisa
  diverifikasi dari Maven/Google (B-APP-01); ini gap terbuka, bukan klaim selesai.
- `app/`: `MainActivity` edge-to-edge + navigasi adaptif 4 workspace
  (NavigationBar HP, NavigationRail layar besar), layar jujur tanpa mesin.
  Saat engine tersedia: Data Studio kini dipisah ke `feature-data-studio/`;
  Analyze memuat katalog, pencarian, pemetaan slot generik, Guided/Expert,
  opsi katalog, validasi pra-Run, menjalankan job/poll, dan menampilkan hasil
  mentah dari engine. Canvas/Output
  masih kerangka awal, belum fitur penuh A5/A4. Analyze screen masih
  menggunakan state Compose `remember`; Data Studio baru memakai `StateFlow`
  ViewModel, tetapi belum memiliki tes ViewModel/UI dan belum mewakili MVI
  lengkap dengan intent/one-shot effects.
- `FakeEngineGateway`/`FakeEngineSession` hanya di `engine-api/src/test`
  (tidak di `src/main`) + tes unit parser/mapper/request-builder/formatter
  ditulis (belum dijalankan — tanpa JDK, lihat B-APP-01).

### A2 — Data Studio (fitur dasar ditulis, belum teruji / belum lengkap)
- Modul baru `feature-data-studio/` memakai MVI dasar (`DataStudioState` +
  `DataStudioViewModel` + `StateFlow`); semua panggilan bridge berjalan di
  `Dispatchers.IO`. Satu `EngineSession` dimiliki root app dan dipinjam oleh
  Data Studio/Analyze, agar dataset yang dibuka dapat dibagi antar-workspace;
  root menutup sesi saat app dilepas.
- Data Studio sekarang memiliki: daftar sample dari katalog mesin, impor SAF
  dengan streaming berkas ke cache (CSV/TSV/Parquet/SAV/ZSAV/DTA/SFORGE),
  pemuatan sample, ekspor CSV via SAF, tampilan metadata, grid 200 baris per
  jendela (permintaan kolom eksplisit, `LazyColumn`, kolom horizontal-scroll),
  navigasi halaman sebelumnya/berikutnya, Column Inspector (`datasetColumnProfile`
  dengan missing/unique/stats/sparkline), Undo/Redo memakai state mesin. Unit
  tests untuk whitelist format & batas halaman ditulis tetapi belum dijalankan.
- Pembatasan jujur: Compute/Recode/Filter/Measure/transformasi belum disediakan
  karena `datasetApply` payload belum ada kontraknya; isu CORE #3 dibuka,
  fallback berjalan dan tidak ada tombol transformasi palsu.
- Grid masih perlu verifikasi compile/UI/performa pada 100k×30; autosave draf,
  edit sel, Measure/transformasi dan operasi dataset belum selesai; A2 belum DoD.
- Keselarasan `main`: `git fetch --all` melihat `origin/main=eb9c9fb` (PLATFORM
  menambah schemas/ownership guard dan memindahkan Charter ke
  `docs/CHARTER.md`). Branch APP direbase ke `origin/main`; master prompt APP
  verbatim tetap juga di `docs/prompts/02-AGEN-2-APP-android-ui.md`.

### Belum dikerjakan / menunggu
- Verifikasi build & tes (B-APP-01): sandbox tidak memiliki JDK/SDK dan Maven
  diblokir; blocker baru untuk `datasetApply` payload B-APP-03 / issue CORE #3.
- A3 Analyze & Console masih parsial: pilihan pemetaan variabel dari `slots`,
  Guided/Expert dengan opsi katalog & default per profil, pencarian katalog,
  validasi pre-run dan pencegahan Run sampai Type Guard memberi `ok=true` kini
  ditambahkan di `app/.../StatForgeApp.kt`; session dibuat sekali di root dan
  dipakai bersama Data Studio/Analyze. Belum ada Console, Cancel, aplikasi
  aksi `fix`, renderer output bertipe, atau tes UI/3-Tap.
- A2/A3 tetap belum lulus DoD karena operasi data menunggu issue #3, build gate
  Android belum bisa dijalankan, dan tes belum bisa dibuktikan.
- A4 Output Studio penuh, A5 Model Canvas, A6 Poles, A7 Pengerasan — lanjut
  berurutan, tanpa menunggu konfirmasi (Charter A.3.1).

## Bukti sesi lanjutan (2026-12-16)
- `git fetch --all`: `origin/main` maju ke `eb9c9fb` (`platform: add CI guard, contract schemas, and save master prompt (#2)`). File APP lama tidak ada pada snapshot main; branch saat ini direbase dan perubahan APP tetap berada di branch ini.
- `PYTHONPATH=/tmp/arena-jsonschema python3 scripts/validate_repo.py` → `PASS: Charter byte-equivalent; 8 schemas: Draft 2020-12 metaschema + 9 sample payloads pass; ownership policy parses.`
- `PYTHONPATH=/tmp/arena-jsonschema python3 scripts/validate_workflows.py` → `PASS: 1 workflow YAML file(s) parse and contain name/on/jobs.`
- `PYTHONPATH=/tmp/arena-jsonschema python3 -m unittest discover -s qa/guard-tests -v` → 7 tes lulus (ownership/content); cache `__pycache__` buatan tes dibersihkan sesudahnya.
- `python3 scripts/guard_ownership.py --branch arena/adf82ae0-statistik-sikikaaaa --base origin/main --head HEAD` → 39 path lulus; `guard_content.py` → tidak ada secret / file >10 MB.
- Parser tata bahasa Tree-sitter Kotlin (dipasang di `/tmp`, bukan repo) → seluruh 17 file Kotlin source/test parse tanpa ERROR pada checkpoint sebelum perubahan sesi terbaru; akan dijalankan ulang sebelum push. Ini **hanya cek sintaks**, bukan compiler Kotlin/Android.
- `bash -n android-app/gradlew`, TOML version catalog parse, seluruh XML Android parse, `git diff --check` → OK.
- `./gradlew --version` tetap gagal karena tidak ada Java/JAVA_HOME; Android tests/lint/assemble tidak dijalankan.

## Checkpoint GitHub
- Commit A1: `f512587` setelah rebase (`app: preserve master prompt and add Android walking skeleton`); commit A2/A3 awal: `681a4a1` (`app: add paged Data Studio and generic analysis mapping`). Keduanya ada di branch aktif.
- Isu dependency: [#3 — specify dataset operation/profile/history contract](https://github.com/0Madz/Statistik-SikikAAAA/issues/3), berlabel `for:core` (non-blocking untuk paging/import/export).
- PR #1: https://github.com/0Madz/Statistik-SikikAAAA/pull/1 — OPEN. Workflow `Repository guard` pada head `c724548` selesai sukses (`gh run watch 49780426945 --exit-status`); jalankan tersebut meliputi workflow/schema/ownership/content guards. Tidak di-merge karena gerbang Android B.6 belum bisa dijalankan dan A1/A2 belum memenuhi DoD.

## Bukti perintah (ringkas, nyata)
- `git status` → branch `arena/adf82ae0-statistik-sikikaaaa`, working tree clean (awal sesi).
- `sha256sum` master prompt → `c8fc1aa174e7b88b905566d5066519a21c1a15c175f336d35e85f47da6aa69a7` (sama persis).
- `gh api repos/android/compose-samples` → Apache-2.0, 23.610★, updated 2026-12-16.
- `bash -n android-app/gradlew` → `Gradle wrapper shell syntax: OK`;
  `python` `tomllib.load` katalog Gradle → `TOML parse: OK`;
  `ElementTree.parse` manifest + strings → semua `XML parse: OK`.
- `git diff --check` → tidak mengeluarkan error.
- `gh issue list --state open` → kosong (tidak ada isu APP untuk ditangani saat audit).
- `java -version` → `command not found`; `./gradlew --version` → keluar 1,
  `JAVA_HOME is not set and no 'java' command could be found` (bukti B-APP-01).
  Gradle/tes Android belum jalan.
