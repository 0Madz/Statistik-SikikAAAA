# Blockers — AGEN-2 `APP`

> Diperbarui: 2026-12-16 (sesi A0–A2). Sesuai Charter A.3 poin 2,
> setiap blocker dicatat **setelah** mencoba ≥ 3 jalan keluar berbeda.

## B-APP-01 — Sandbox tanpa JDK, Android SDK, dan akses Maven/Google (KERAS)

**Dampak:** `./gradlew testDebugUnitTest`, `lintDebug`, dan `assembleDebug`
tidak dapat dijalankan di sandbox ini. Kerangka A1 belum terverifikasi build.

**Bukti audit (2026-12-16):**
- `java: command not found`; `ANDROID_HOME` kosong; tidak ada `sdkmanager`/`gradle`.
- `curl` ke `repo.maven.apache.org`, `dl.google.com`, `services.gradle.org`,
  `repo1.maven.org` → kosong (diblokir). Hanya `github.com`/`api.github.com` yang lolos.

**Tiga jalan keluar yang sudah dicoba:**
1. **apt** (`apt-get` ada, sumber Debian) — sumber paket tidak terjangkau
   dari sandbox yang sama (host di luar allowlist); tidak menghasilkan JDK.
2. **JDK dari GitHub** (Temurin releases di `github.com` — host diizinkan,
   `curl -I` 200) — JDK *bisa* diunduh, tetapi **Android SDK**
   (`dl.google.com`) dan **dependensi AGP/Compose/Kotlin** (Maven Central /
   Google Maven) tetap diblokir, sehingga build Android tetap mustahil.
3. **Gradle dari GitHub** (`github.com/gradle/gradle` — `curl -I` 200) —
   Gradle bisa diunduh, tetapi wrapper Gradle resmi menarik dari
   `services.gradle.org` (diblokir) dan semua dependensi proyek dari
   Maven/Google (diblokir). Jalan ini tidak membuka build.

**Fallback yang dijalankan (B.7 + A.11):** seluruh pekerjaan A0 selesai;
kerangka A1 ditulis struktural-benar; verifikasi build diserahkan ke CI
PLATFORM (yang memiliki jaringan Maven/Google). Blocker ini **bukan** alasan
berhenti — pekerjaan berlanjut ke A2–A5 (kode sumber) tanpa klaim build hijau.

## B-APP-02 — `engine-bridge` & `rust-core` belum ada di `main` (DIHARAPKAN)

Sesuai B.7: lanjutkan penuh dengan `FakeEngineGateway` (hanya tes) dan
layar jujur "mesin belum terpasang" (produksi). Setiap awal siklus:
`git fetch` dan cek apakah `rust-core/` / `android-app/engine-bridge/`
sudah masuk `main`; bila ya, rebase dan jalankan integrasi nyata.
Status setelah `git fetch --all` pada 2026-12-16: `origin/main` berada di
`b7d6945`; berisi Charter, schemas, CI guard, dokumentasi PLATFORM dan tes
kontrak, tetapi belum ada `rust-core/` atau `android-app/engine-bridge/`.
Branch APP direbase ke `origin/main`; lanjutkan dengan fallback.

## B-APP-03 — Kontrak payload `datasetApply` v1 (TERATASI DI MAIN)

Issue [#3](https://github.com/0Madz/Statistik-SikikAAAA/issues/3) diselesaikan
melalui PR #4 (merge commit `392a5eb`). Schema request/response, contoh 13
operasi, aturan revision, atomisitas, dan konflik tersedia di
`contracts/v1/dataset-operation*.schema.json`, `contracts/v1/examples/`, dan
`docs/adr/PLATFORM-0002-dataset-operation-contract.md`. AGEN-2 sekarang membangun
payload dari schema itu; tidak lagi ada blocker kontrak untuk `datasetApply`.

**Catatan tegas:** schema ini tidak membuktikan CORE runtime tersedia. Pada
`origin/main=b7d6945` masih tidak ada `rust-core/` maupun `engine-bridge`; operasi
hanya dapat dikonfirmasi ketika backend nyata terpasang.

## B-APP-04 — Shape response Undo/Redo dan Column Profile belum dispesifikasikan (RINGAN / for:core)

Kontrak operasi merge menetapkan result `dataset_info`, tetapi tidak menentukan
success response `datasetUndo/Redo` maupun skema `datasetColumnProfile`.
Permintaan spesifik dicatat di [issue #8](https://github.com/0Madz/Statistik-SikikAAAA/issues/8).
UI mengonsumsi field yang disebut Charter, tetapi tidak mengklaim integration
teruji. Tidak menghambat pembuatan payload operasi yang kini tervalidasi.

## B-APP-05 — getartcraft.com tidak dapat diakses (RINGAN)

Host di luar allowlist sandbox. Dilanjutkan dengan pengetahuan M3 Expressive
terverifikasi; dicatat jujur di `docs/design/references/getartcraft.md`.
