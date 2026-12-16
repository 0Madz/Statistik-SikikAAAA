# Traceability — AGEN-2 `APP` (Completion Audit, Charter A.3.8)

> Matriks: setiap persyaratan master prompt → pewujud → tes/bukti.
> Status jujur per 2026-12-16 (A0 selesai, A1 belum lulus build gate, A2 dasar ditulis). **Tidak ada klaim
> hijau tanpa perintah yang dijalankan.**

| # | Persyaratan (sumber) | Pewujud | Tes / bukti | Status |
|---|---|---|---|---|
| 1 | Master prompt tersimpan sebagai memory di workspace + GitHub (instruksi pemilik) | `docs/prompts/02-AGEN-2-APP-android-ui.md` | `sha256sum` sama dengan unggahan (`c8fc1aa1…`) | ✅ Selesai |
| 2 | Audit sandbox A0 (B.8) | `docs/progress/app.md` §A0 | `java -version` → not found; `curl` Maven/Google → kosong | ✅ Selesai |
| 3 | Studi 6 referensi B.3 + lisensi/atribusi | `docs/design/references/*.md` (6) | `gh api repos/...` (lisensi terverifikasi) | ✅ Selesai (getartcraft jujur diblokir) |
| 4 | Bahasa desain tersintesis (B.3, DoD-3) | `docs/design/design-language.md` | Dokumen + tema `core-designsystem/` | ✅ A0 selesai; implementasi penuh A6 |
| 5 | ADR arsitektur & versi (B.2, B.8-A0) | `docs/adr/APP-0001-arsitektur-dan-versi.md` | Versi ditandai kandidat/tidak terverifikasi (jujur) | ✅ Selesai |
| 6 | `EngineGateway` A.7.2 persis kontrak | `android-app/engine-api/src/main/.../EngineGateway.kt` | Tes kontrak/parser ditulis, belum dijalankan | ⚠️ Ditulis, belum teruji (B-APP-01) |
| 7 | `EngineGatewayLoader` refleksi + null jujur | `engine-api/.../EngineGateway.kt` (`EngineGatewayLoader`) | Refleksi runtime belum dapat diuji tanpa Android build | ⚠️ Ditulis, belum teruji |
| 8 | Parser JSON A.7.3/A.7.4 + forward-compatible (A.10) | `engine-api/.../EngineJson.kt` | `EngineJsonTest` fixture kecil (belum dijalankan) | ⚠️ Parser katalog, sample, dataset, rows, job, validation ditulis |
| 9 | Mapper galat manusiawi A.7.6 (DoD-5) | `engine-api/.../EngineErrorMapper.kt` | `EngineJsonTest` memastikan teks technical tidak bocor (belum dijalankan) | ⚠️ Ditulis, belum teruji |
| 10 | Navigasi adaptif 4 workspace (B.5) | `app/.../StatForgeApp.kt` (NavigationBar HP / NavigationRail wide) | UI test belum ditulis | ⚠️ Kerangka A1; belum pill/FloatingToolbar atau fitur penuh |
| 11 | Layar "mesin belum terpasang" jujur (B.2/B.7) | `app/.../StatForgeApp.kt` | inspeksi source; Compose belum dijalankan | ⚠️ Ditulis, belum teruji |
| 12 | Alur A1 katalog → sample → validasi → run/poll → hasil | `app/.../StatForgeApp.kt` + `RequestBuilder.kt` | Tidak ada engine-bridge dalam repo; UI flow tidak dapat dijalankan | ⚠️ Source ditulis, belum diuji/integrasi |
| 13 | `FakeEngineGateway` hanya di tes (B.2) | `engine-api/src/test/.../FakeEngineGateway.kt` | `find`/audit source | ⚠️ Ditulis; belum teruji |
| 14 | Gerbang B.6 (`testDebugUnitTest`, `lintDebug`, `assembleDebug`) | — | **Tidak dijalankan** (tanpa JDK/SDK/Maven) | ❌ Terblokir B-APP-01 → CI PLATFORM |
| 15 | Enam hukum UX B.4 (DoD-2) | `design-language.md`, A1 screen | Belum ada bukti tes 3-Tap; Guided/Expert, Type Guard fixes, console, undo/autosave belum implementasi | ⚠️ Sebagian desain; bukan DoD |
| 16 | Data Studio sample/SAF import-export, paging, inspector, Undo/Redo, 13 operation actions (B.5.1) | `feature-data-studio/` + shared EngineSession; `DatasetOperationFactory` & revision guard | Unit tests whitelist/page bounds/factory ditulis; belum dijalankan; runtime CORE tak tersedia | ⚠️ Payload UI dibentuk sesuai kontrak; integration, edit-in-grid, autosave, perf belum |
| 17 | `datasetApply` operation request/result schema | `contracts/v1/dataset-operation*.schema.json` (PR #4); `engine-api/DatasetOperations.kt` | CI schema tests pass pada main; Kotlin builder tests ditulis, belum dijalankan | ✅ Kontrak tersedia; runtime CORE belum ada |
| 18 | Undo/Redo & `datasetColumnProfile` response schema | `docs/blockers/app.md` + issue #8 `for:core` | Tidak ada schema/fixture success response yang cukup | ⛔ Respons belum dispesifikasikan; B-APP-04 |
| 19 | Analyze & Console penuh / Output Studio / Canvas (B.5.2–4) | Analyze: search, slot mapping, Guided/Expert, defaults, pre-Run validation, job cancel; `feature-output/OutputStudioRoute.kt`: typed table/chart/text/model/reference renderers, table export, result cards | UI/build/integration tests belum dijalankan; CORE absent | ⚠️ Analyze parsial; Output Studio parsial (tap crosshair/tooltip, SVG/PNG, table pairing by matching IDs/keys; no persistent history; row-order fallback must be reviewed); Model Canvas awal (drag/modes/indicators/paths, local undo/autosave, JSON import/export; no engine project or run integration); Console/fixes/advanced canvas belum |
| 20 | Completion Audit 2 putaran + laporan akhir (A.3.7–8) | File ini | Putaran 1: 2026-12-16 (diperbarui untuk kontrak operasional) | ⏳ Putaran 2 setelah A7 |

**Putaran audit 1 (2026-12-16):** seluruh prompt dibaca ulang sebagai auditor
skeptis. Celah yang ditemukan & diperbaiki hingga kini: (a) versi Gradle
sempat tampak final → ditandai kandidat + ADR; (b) `storytold` sempat
diasumsikan repo tunggal → dikoreksi (404, org ada); (c) klaim build sempat
berisiko → ditegaskan BELUM terverifikasi; (d) bentuk `datasetApply` yang
awalnya belum ada kini ditetapkan di PR #4 dan UI memakai schema itu; (e) profile
& history response shape tetap terbuka di issue #8. Putaran 2 wajib diulang
setelah A7 sebelum laporan akhir.
