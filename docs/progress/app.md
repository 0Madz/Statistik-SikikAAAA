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
  tests untuk whitelist format, batas halaman, request factory (AST/no-code,
  clear-filter, typed missing values, dummy-list invariants) ditulis tetapi
  belum dijalankan.
- PR #4 memasukkan DatasetOperation v1 ke `main` (PR merge commit `392a5eb`):
  13 operasi, request/response schema, contoh, `expected_revision`, konflik,
  aturan revision dan atomisitas. `engine-api/DatasetOperations.kt` menyediakan
  envelope ber-revision; `feature-data-studio/DatasetOperationFactory.kt`
  membentuk schema-shaped args tanpa mengevaluasi teks user sebagai kode.
  Dialog Transformasi kini mencakup set_measure, rename, compute AST, recode,
  filter/clear, value labels, user-missing, edit_cell, sort, drop_column,
  make_dummies, split, dan weight; result dicek revision/result consistency.
- Kontrak operasi kini tersedia; batas nyata adalah belum ada runtime CORE
  (`rust-core/`/`engine-bridge` belum masuk main), jadi operasi tidak bisa
  diuji terhadap mesin. Undo/Redo dan Column Profile success response juga
  belum punya schema persis; issue #8 `for:core` dibuka.
- Grid 100k×30, SAF/performa, UI flows dan autosave draft tetap perlu diuji /
  dikembangkan; A2 belum DoD.
- `git fetch --all` terbaru melihat `origin/main=b7d6945` (PLATFORM menambah
  kontrak operasi + tes; snapshot main kembali belum memuat jalur APP). Branch
  APP direbase ke main dan perubahan APP dipertahankan; master prompt verbatim
  tetap di `docs/prompts/02-AGEN-2-APP-android-ui.md`.

### Belum dikerjakan / menunggu
- Verifikasi build & tes (B-APP-01): sandbox tidak memiliki JDK/SDK dan Maven
  diblokir. Operasi v1 terdefinisi, tetapi belum ada CORE runtime/bridge untuk
  integration test (B-APP-02); bentuk success response history/profile di
  issue CORE #8 (B-APP-04).
- A3 Analyze & Console masih parsial: pilihan pemetaan variabel dari `slots`,
  Guided/Expert dengan opsi katalog & default per profil, pencarian katalog,
  validasi pre-run dan pencegahan Run sampai Type Guard memberi `ok=true` kini
  ditambahkan di `app/.../StatForgeApp.kt`; session dibuat sekali di root dan
  dipakai bersama Data Studio/Analyze. Tombol Cancel memanggil `EngineJob.cancel`
  dan menutup job setelah polling berhenti; belum ada Console, aplikasi aksi
  `fix`, atau tes UI/3-Tap.
- A2/A3 tetap belum lulus DoD: CORE runtime/bridge belum tersedia, Android
  build gate tidak bisa dijalankan, dan tes UI/performa belum dibuktikan.
- A4 Output Studio kini memiliki modul Compose yang membaca result contract dan
  merender tabel, chart dasar (line/step/points/bars/CI), model stats, text,
  references/DOI, collapsible result cards, serta ekspor tabel CSV/HTML/LaTeX
  via `EngineSession.exportTable`; Analyze menyimpan hasil sesi dan memberi
  tautan ke Studio. Chart menerima tap untuk tooltip/crosshair titik terdekat
  dan dapat diekspor sebagai SVG atau PNG 2×. Compare memasangkan tabel dengan
  ID dan column keys yang sama serta menunjukkan delta numerik; fallback row
  order perlu ditinjau. Hasil belum persisten, dan tanpa engine/runtime belum
  bisa diuji.
- A5 Model Canvas kini dimulai: `feature-canvas/ModelCanvasRoute.kt` menyediakan
  konstruk draggable, Reflective/Formative/Composite, indikator, jalur berarah,
  zoom, auto-layout, Undo/Redo lokal, auto-save draft private, dan ekspor/impor
  model JSON melalui SAF. Draft dirender offline dan berbentuk bagian `model`
  tanpa mengklaim integrasi run; higher-order/moderation, pan/haptic, projectSave/
  Open, modelImport, hasil model langsung, serta UI/build tests belum ada.
- A6 Poles dan A7 Pengerasan belum dikerjakan; DoD tetap belum lulus.

## Bukti sesi lanjutan setelah kontrak operasi (2026-12-16)
- `git fetch --all`: `origin/main` maju sampai `b7d6945`; PR #4 (`392a5eb`) menambahkan request/response schema operasi dataset, 13 contoh, aturan revision/atomicity, dan tes kontrak. Branch APP direbase ke main (berkas APP tetap dipertahankan) dan commit implementasi operasi `a85dbc6` sudah di-push ke branch sesi.
- `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=/tmp/arena-jsonschema python3 scripts/validate_repo.py` → `PASS: Charter byte-equivalent; 10 schemas: Draft 2020-12 metaschema, contract examples, and operation examples pass; ownership policy parses.`
- `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=/tmp/arena-jsonschema python3 scripts/validate_workflows.py` → `PASS: 1 workflow YAML file(s) parse and contain name/on/jobs.`
- `python3 -m unittest discover -s qa/guard-tests -v` → 10/10 tes lulus; `python3 -m unittest discover -s qa/contract-tests -v` → 9/9 tes lulus (termasuk schema operation/error/conflict).
- Parser Tree-sitter Kotlin (dipasang di `/tmp`, bukan repo) → seluruh 20 file Kotlin source/test parse tanpa syntax error. Ini **hanya cek tata bahasa**, bukan compiler Kotlin/Android.
- `tomllib`/XML parse → 17 aliases dan semua manifest/resources valid; `bash -n android-app/gradlew`, `git diff --check` → OK.
- `./gradlew --version` belum dapat dijalankan: sandbox tidak memiliki Java/JAVA_HOME; tes Android/lint/assemble tetap belum dijalankan.

## Checkpoint GitHub
- Issue #3 (kontrak operasi) ditutup setelah PR #4; issue #8 meminta response schema history/profile `for:core`.
- PR #1 tetap OPEN; branch direbase pada `origin/main=b7d6945`. Head `0a0e8c3` (PNG export) sudah dipush dan Repository guard sukses (`gh run watch 49784047757 --exit-status`); tes Android tetap belum tersedia.
- Tidak di-merge karena Android B.6 belum dijalankan dan DoD A1/A2 belum terpenuhi.

## Bukti perintah (ringkas, nyata)
- `git status` → branch `arena/adf82ae0-statistik-sikikaaaa`, working tree clean (awal sesi).
- `sha256sum` master prompt → `c8fc1aa174e7b88b905566d5066519a21c1a15c175f336d35e85f47da6aa69a7` (sama persis).
- `gh api repos/android/compose-samples` → Apache-2.0, 23.610★, updated 2026-12-16.
- `bash -n android-app/gradlew` → `Gradle wrapper shell syntax: OK`;
  `python` `tomllib.load` katalog Gradle → `TOML parse: OK`;
  `ElementTree.parse` manifest + strings → semua `XML parse: OK`.
- `git diff --check` → tidak mengeluarkan error.
- `gh issue list --state open` → kosong pada audit awal A0; isu kontrak #3 ditutup setelah PR #4, isu response #8 kini terbuka.
- `java -version` → `command not found`; `./gradlew --version` → keluar 1,
  `JAVA_HOME is not set and no 'java' command could be found` (bukti B-APP-01).
  Gradle/tes Android belum jalan.
