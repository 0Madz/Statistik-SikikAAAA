# ADR APP-0001 — Arsitektur Android & Versi Toolchain

> Pemilik: AGEN-2 `APP` · Status: diterima (A0) · Tanggal: 2026-12-16

## Keputusan
1. **Arsitektur:** Clean Architecture + MVI (state tunggal imutabel, intent,
   efek sekali pakai), Kotlin Coroutines/Flow. Semua panggilan
   `EngineSession` di `Dispatchers.Default/IO` (panggilan sinkron, Charter A.7.2).
2. **Modul Gradle:** `engine-api` (antarmuka murni A.7.2 + parser JSON
   kotlinx.serialization + `EngineGatewayLoader`), `core-designsystem`
   (tema M3 Expressive), `core-common` (formatter APA, mapper galat manusiawi),
   `feature-*` (A2–A5), `app` (Activity, navigasi adaptif, DI ringan).
3. **Mesin opsional:** `:app` memakai `implementation(project(":engine-bridge"))`
   **kondisional**; `settings.gradle.kts` melakukan `include(":engine-bridge")`
   hanya bila direktorinya ada. Tanpa mesin, aplikasi menampilkan layar jujur
   "Mesin statistik belum terpasang pada build ini" — bukan data palsu.
4. **Test double:** `FakeEngineGateway` hanya di `src/test`/`src/androidTest`,
   tidak pernah di `src/main` (Zero Mock di produksi, Charter A.9).
5. **Penyimpanan lokal (B.4 hukum 5):** draf kanvas & pilihan variabel
   disimpan sebagai JSON di `filesDir` aplikasi (tanpa database) — cukup
   untuk draf, mudah di-backup sebagai `.sforge`, tanpa dependensi baru.
   Keputusan ini dapat direvisi bila kebutuhan query bertambah.

## Versi toolchain — status verifikasi (jujur, Charter A.9 anti-halusinasi)

| Item | Nilai di `gradle.properties` / katalog | Status |
|---|---|---|
| `minSdk` | 26 (tetap, Charter A.9) | ✅ Tetap kontrak |
| Gradle Wrapper | 8.11.1; wrapper jar/scripts diambil dari tag resmi Gradle `v8.11.1` via GitHub API | ✅ Rilis/tag tersedia; ❌ distribusi `services.gradle.org` tidak dapat diunduh dari sandbox; kompatibilitas bersama AGP masih perlu uji CI |
| `compileSdk` / `targetSdk` | 35 / 35 (placeholder terverifikasi-sebagian) | ⚠️ **Tidak terverifikasi** dari Maven/Google pada 2026-12-16 (host diblokir di sandbox). Wajib diverifikasi ulang di CI PLATFORM sebelum rilis; jangan dianggap final. |
| AGP / Kotlin / Compose / Material 3 | Dinyatakan di `gradle/libs.versions.toml` sebagai **kandidat** | ⚠️ **Tidak terverifikasi** (Maven Central & Google Maven diblokir). API M3 Expressive (`MaterialExpressiveTheme`, `MotionScheme.expressive()`, `FloatingToolbar`, dll.) dipakai sesuai dokumentasi resmi yang diketahui; versi persis yang memuatnya wajib dikonfirmasi dari Maven nyata sebelum build pertama. |
| JDK | 17 (standar AGP modern) | ⚠️ Tidak tersedia di sandbox (tanpa `java`); tidak teruji build. |

**Alasan tidak menebak:** Charter A.9 melarang menebak versi. File Gradle
A1 ditulis dengan nilai kandidat yang ditandai jelas; verifikasi versi adalah
tugas pertama yang dapat dilakukan begitu jaringan Maven/Google tersedia
(CI PLATFORM), dan dicatat sebagai blocker di `docs/blockers/app.md`.

## Konsekuensi
- Build Android **belum dapat dijalankan** di sandbox ini (tanpa JDK/SDK/
  akses Maven). Kerangka A1 ditulis tetapi **belum terverifikasi build** —
  tidak diklaim hijau.
- UI walking skeleton A1 saat ini memakai state Compose `remember`; pola MVI
  dipilih sebagai arsitektur target tetapi belum diterapkan. ViewModel/reducer
  dan tes state wajib sebelum memperluas fitur A2+.
- Tema saat ini memakai API Material 3 dasar yang stabil (dynamic color,
  skema akademik, AMOLED); API khusus Expressive (`MaterialExpressiveTheme`,
  `MotionScheme.expressive()`, `FloatingToolbar`, dsb.) sengaja belum dipanggil
  karena versi yang memuat API itu tidak dapat diverifikasi. Ini gap A1/A6
  terbuka, bukan klaim kepatuhan visual penuh.
- PLATFORM (CI) adalah jalur verifikasi build resmi (Charter A.11).
