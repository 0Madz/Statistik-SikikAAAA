# Blockers — AGEN-2 `APP`

> Diperbarui: 2026-12-16 (sesi A0/A1 pertama). Sesuai Charter A.3 poin 2,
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
Status 2026-12-16: repo hanya berisi `LICENSE` (commit awal `aea995c`).

## B-APP-03 — getartcraft.com tidak dapat diakses (RINGAN)

Host di luar allowlist sandbox. Dilanjutkan dengan pengetahuan M3 Expressive
terverifikasi; dicatat jujur di `docs/design/references/getartcraft.md`.
