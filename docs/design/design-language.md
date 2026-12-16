# Bahasa Desain StatForge — Material 3 Expressive untuk Aplikasi Statistik

> Pemilik: AGEN-2 `APP` · Status: A0 (sintesis referensi B.3) · Tanggal: 2026-12-16
> Sumber referensi dan lisensinya: `docs/design/references/`. Dokumen ini adalah
> **sintesis orisinal** — hanya pola/ide yang diserap; tidak ada kode referensi
> yang disalin (terutama dari repo berlisensi GPL-3.0, lihat catatan lisensi).

## 1. Prinsip

1. **Statistik itu serius, tampilannya tidak kaku.** StatForge dipakai peneliti
   (mahasiswa, dosen, analis) untuk keputusan nyata. Antarmuka harus terasa
   *editorial dan akademik* — seperti jurnal bereputasi — bukan seperti dasbor
   SaaS generik. Hierarki tipografi dan ruang napas adalah fitur, bukan hiasan.
2. **Satu ketukan = satu makna.** Setiap tombol melakukan sesuatu yang nyata
   (Zero Dead UI). Tidak ada ikon dekoratif yang bisa diketuk.
3. **Angka adalah warga kelas satu.** Semua angka tabel memakai
   `fontFeatureSettings = "tnum"` (tabular figures) agar kolom tidak "bergetar"
   saat nilai berubah. Format APA 7th: *p* tanpa nol di depan (*p* = .03),
   *M*/*SD*/*β*/*R*² dengan konvensi jurnal.
4. **Mesin yang jujur, UI yang manusiawi.** Galat mentah dari Rust tidak pernah
   tampil; hanya pesan manusiawi + aksi yang disarankan (B.4 hukum 6).
5. **Gerak punya makna.** Animasi menjelaskan perubahan state (hasil masuk,
   kanvas snap, profil berganti) — bukan sekadar mempercantik.

## 2. Jangkar sintesis (keputusan tegas)

| Referensi | Peran di StatForge | Yang diserap (pola/ide) |
|---|---|---|
| **Orion-Store** (GPL-3.0) | **Jangkar bahasa M3 Expressive** | Kartu katalog berhierarki dengan tonal elevation bertingkat, pill navigation, chip kategori, empty-state editorial. *Hanya pola — kode tidak disalin (GPL).* |
| **compose-samples** (Apache-2.0) | **Acuan arsitektur & adaptivitas** | Struktur Clean + MVI, `WindowSizeClass`, NavigationSuite, state hoisting, preview & testability. |
| **Material-3-Design-Kit** (Apache-2.0) | **Token & komponen M3** | Skala warna/tonal, bentuk, tipografi M3 sebagai titik awal token StatForge. |
| **Rhythm** (GPL-3.0) | **Kekayaan interaksi & layar padat-informasi** | Motion spring yang hidup, pola layar pemutar yang padat tapi terbaca, micro-interaction taktil. *Hanya pola — kode tidak disalin (GPL).* |
| **getartcraft.com** | **Karakter visual editorial/kreatif** | Ritme editorial, hierarki judul, ruang putih berani. (Situs tidak dapat diakses dari sandbox — dicatat jujur di `references/getartcraft.md`.) |
| **storytold** (org; MIT/Apache-2.0) | **Karakter visual kreatif** | Suite aplikasi kreatif lokal: identitas visual per-modul yang kuat namun konsisten. |

**Mengapa cocok untuk aplikasi statistik:** peneliti bekerja berjam-jam dengan
tabel dan grafik. Bahasa editorial (Orion-Store + ArtCraft) membuat hasil
terasa "siap kutip di jurnal"; arsitektur compose-samples membuat 4 workspace
tetap stabil di HP maupun DeX; motion Rhythm membuat kanvas SEM terasa hidup
tanpa mengorbankan keterbacaan angka.

## 3. Token desain

### 3.1 Warna
- **Dynamic Color (Material You)** sebagai basis: seed warna akademik
  (biru tinta / teal peneliti) yang di-tone menjadi skema terang & gelap.
- **Palet akademik ber-kontras tinggi (WCAG AA)** untuk permukaan data:
  kontras teks ≥ 4.5:1 untuk teks normal, ≥ 3:1 untuk teks besar/ikon.
- **Pure Black AMOLED Dark Mode** (`#000000` background) sebagai opsi eksplisit
  di pengaturan — bukan sekadar "dark theme" abu-abu.
- Warna status hasil (perhatian HTMT/indikator) memakai tonal lembut, bukan
  merah neon. Tidak ada gradien neon generik, tidak ada blur glassmorphism.

### 3.2 Tipografi
- Skala M3 Expressive (Display → Label) dengan **dua peran**: teks UI
  (sans, mudah dibaca di layar kecil) dan **angka data** (tabular `tnum`,
  tabular-nums untuk semua sel tabel, sumbu grafik, dan badge hasil).
- Judul kartu hasil bergaya editorial: besar, tegas, dengan metadata kecil
  (metode, profil, seed, versi mesin) — seperti caption jurnal.
- Skala font besar (aksesibilitas): layout tidak boleh memotong teks pada
  skala font 1.3×; semua label memakai `maxLines` + ellipsis yang disengaja,
  bukan terpotong diam-diam.

### 3.3 Bentuk & elevasi
- Skala bentuk M3 Expressive: kartu editorial memakai sudut besar dengan
  **hierarki tonal** (surface → surfaceContainer → surfaceContainerHigh),
  bukan kartu seragam tanpa hierarki.
- Morphing pada `LoadingIndicator` dan transisi antar-state memakai
  `MotionScheme.expressive()` (spring physics).
- Elevasi: tonal elevation diutamakan; bayangan hanya untuk sheet/dialog.

### 3.4 Spasi & ritme
- Ritme 4dp/8dp. Layar data (Data Studio) padat tapi berbaris rapi;
  layar hasil (Output Studio) lega dan editorial.
- Zona jangkauan ibu jari: aksi primer (Run, Simpan) di bagian bawah layar
  pada HP; pemetaan variabel di `ModalBottomSheet` bawah.

### 3.5 Motion
- `MotionScheme.expressive()` untuk semua transisi state.
- Predictive Back aktif; Edge-to-Edge dengan `WindowInsets` rapi
  (status/nav bar tidak menutupi konten).
- `HapticFeedback` taktil pada: snap kanvas, ganti profil, selesai hitung,
  aksi Undo/Redo.

## 4. Pola komponen

| Pola | Dipakai di | Catatan |
|---|---|---|
| Pill navigation / `FloatingToolbar` (HP) | Navigasi 4 workspace | Target sentuh ≥ 48dp, `contentDescription` bermakna, TalkBack. |
| `NavigationRail` + split-pane (tablet/DeX) | `WindowSizeClass` ≥ medium | Katalog kiri, detail kanan; tidak ada layar yang "hilang" saat rotasi. |
| Kartu editorial berhierarki | Output Studio, katalog metode | Judul + metadata + isi + aksi; dapat dilipat & dibandingkan. |
| Chip | Peringatan Type Guard, filter katalog, status `planned` | Chip peringatan sopan + tombol aksi dari `fix`. |
| `ModalBottomSheet` | Column Inspector, pemetaan variabel | Zona ibu jari; drag handle; Predictive Back. |
| `ButtonGroup` / `SplitButtonLayout` | Saklar profil SPSS/Stata/EViews/SmartPLS/Neutral | Satu pilihan aktif; haptik saat ganti. |
| `LoadingIndicator` morphing | Progres `poll()` 0–100% | Progres nyata dari mesin, bukan animasi palsu. |

## 5. Larangan (anti-"AI slop")

- ❌ Gradien neon generik, blur glassmorphism murahan.
- ❌ Emoji pada tab/tombol utama.
- ❌ Kartu seragam tanpa hierarki.
- ❌ Angka tabel tanpa `tnum`.
- ❌ Tombol/layar mati; hasil palsu hardcoded; `todo!()` di kode produksi.
- ❌ Menampilkan `technical`/`errorJson` mentah kepada pengguna.

## 6. Aksesibilitas

- Target sentuh ≥ 48dp; `contentDescription` bermakna; dukungan TalkBack;
  skala font besar; kontras diuji (WCAG AA).
- Grafik interaktif menyediakan tooltip sentuh (crosshair) dan ringkasan
  teks alternatif untuk pembaca layar.

## 7. Status implementasi

Fondasi awal token diimplementasikan di `android-app/core-designsystem/`
(skema akademik, dynamic color Android 12+, AMOLED sebagai parameter tema,
tipografi dan tnum). API khusus M3 Expressive (`MaterialExpressiveTheme`,
`MotionScheme.expressive()`, `FloatingToolbar`, dan komponen lain) belum
terpasang karena versi material3 dan dependensinya tak bisa diverifikasi
(sandbox memblokir Maven/Google); lihat ADR APP-0001 dan blocker B-APP-01.
Token motion, skala aksesibilitas teruji, dan komponen Expressive tetap harus
dituntaskan pada A6. Kerangka A1 belum terverifikasi build (tanpa JDK/SDK).
Setiap token yang berubah wajib dicatat di ADR `APP-*`.
