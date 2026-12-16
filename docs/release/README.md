# Gerbang dan prosedur rilis StatForge

## Status saat ini

**Belum ada kandidat rilis.** Repo belum memiliki `android-app/`, Gradle wrapper, APK, signing configuration, atau dependensi aplikasi untuk diaudit. Tidak ada workflow rilis; dokumen ini menetapkan gerbang yang harus dipenuhi saat proyek produk hadir, bukan bukti bahwa build/rilis telah diuji.

Jangan membuat, menandatangani, atau mengunggah APK placeholder. Hanya APK yang dibuat dari source produk dan build yang berhasil boleh menjadi artefak.

## Prasyarat Go/No-Go

Semua kotak wajib berstatus lulus sebelum rilis produksi:

- [ ] Tag dan commit rilis berada pada `main`, seluruh required checks sukses, serta catatan perubahan mengambil progres CORE, APP, dan PLATFORM.
- [ ] Android release build berhasil memakai Gradle wrapper dan versi toolchain yang dikunci repo; target produksi minimal `arm64-v8a`.
- [ ] Tes kontrak terhadap output mesin nyata dan tes aplikasi yang relevan lulus; tidak ada status fixture/schema-only yang salah disebut tes produk.
- [ ] Seluruh native `.so` di APK lolos `scripts/verify_elf_alignment.sh` dengan batas 16 KB. Tes synthetic ELF/APK tidak memenuhi gerbang ini.
- [ ] Dependency audit Cargo dan Gradle selesai dari manifest/lockfile nyata; GPL/AGPL/LGPL serta source tak disetujui tidak masuk APK. `THIRD_PARTY_LICENSES` berasal dari dependency graph yang sama dengan build.
- [ ] APK diverifikasi oleh Android SDK `apksigner`; fingerprint signer, package/version, SHA-256, dan commit source dicatat.
- [ ] Artefak diuji dan jalur distribusi, rollback, serta status komponen yang belum diimplementasikan dinyatakan jujur.

Jika satu kotak belum bisa dibuktikan, **No-Go** untuk produksi; catat penyebab dan bukti di `docs/blockers/platform.md`.

## Bentuk workflow ketika Android project tersedia

Buat workflow hanya setelah Gradle project/wrapper nyata muncul:

1. Pull request menjalankan tes cepat dan debug build. Release build berjalan pada `push` ke `main`/tag rilis, bukan duplikat pada setiap PR.
2. Pemicu hanya `main` dan tag versi yang disetujui repo; perubahan dokumen saja tidak memicu build berat. Build release menggunakan concurrency group yang **tidak** membatalkan rilis berjalan.
3. Pin action/toolchain yang benar-benar dipakai dan diverifikasi upstream; gunakan Gradle cache yang sesuai, tanpa cache ganda. Terapkan `timeout-minutes`, permission minimal, dan retensi artefak pendek (7 hari untuk artefak CI sementara).
4. Workflow memakai keystore/signing material hanya melalui secret store CI; jangan pernah menyimpan secret di repo, log, artefak, atau chat. Nama secret/format ditetapkan saat project signing nyata dibuat, bukan ditebak sekarang.
5. Setelah semua gerbang lulus, unggah APK dan `THIRD_PARTY_LICENSES`; buat GitHub Release dari tag serta catatan rilis yang merangkum progres ketiga agen dan hash SHA-256.

## Bila signing secret belum tersedia

Charter meminta pipeline tetap menghasilkan APK debug-signed yang diberi label secara eksplisit saat secret rilis tidak ada. Artefak itu **bukan APK produksi**: catat status `UNSIGNED_FOR_PRODUCTION / DEBUG-SIGNED`, jangan klaim telah diverifikasi signer produksi, dan jangan promosikan sebagai distribusi publik produksi. Setelah signing tersedia, jalankan ulang workflow dari source/tag yang sama dan ulangi verifikasi APK.

## Bukti yang tersedia sekarang

`qa/guard-tests/test_elf_alignment.py` menguji verifier dengan ELF sementara 16 KB/4 KB dan ZIP APK synthetic. Ini memverifikasi perilaku skrip saja. Belum ada bukti alignment library NDK StatForge, audit lisensi Android, verifikasi signing, atau APK rilis.
