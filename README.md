# StatForge

StatForge dirancang sebagai aplikasi statistik Android yang berjalan lokal, dengan mesin analisis Rust dan aplikasi Kotlin. Cakupan metode dan antarmuka lintas komponen ditetapkan dalam [Charter](docs/CHARTER.md); rencana kerja platform lengkap tersimpan di [master prompt Agen-3](docs/prompts/03-AGEN-3-PLATFORM-ci-qa-rilis.md).

## Kondisi repositori

Repositori saat ini masih pada tahap fondasi. Belum ada `rust-core/`, `android-app/`, katalog mesin, ataupun workflow build aplikasi. Karena itu APK, oracle terhadap mesin, tes emulator, dan rilis belum dapat dijalankan. Jangan menganggap kontrak atau kerangka CI sebagai bukti bahwa mesin statistik sudah tersedia.

- [Status dan bukti kerja](docs/STATUS.md)
- [Progres PLATFORM](docs/progress/platform.md)
- [Catatan CI](docs/ci/README.md)

## Pengembangan

Saat ini belum ada target build produk. Pemeriksaan fondasi yang tersedia:

```sh
python3 scripts/guard_ownership.py --base origin/main --head HEAD
python3 scripts/validate_repo.py
bash scripts/status.sh
```

Bila mesin menyediakan keluaran JSON `list_methods()`, status juga dapat menghitung metode yang `implemented` dan `planned` dari file katalog tersebut (bukan dari perkiraan):

```sh
STATFORGE_CATALOG_JSON=/path/to/list-methods.json bash scripts/status.sh
```

Ketika direktori Rust dan Android ditambahkan, workflow terkait akan aktif sesuai jalur yang berubah. Persyaratan produk dan antarmuka antartim ada di Charter; jangan mengimplementasikan integrasi dengan menebak versi dependensi yang belum dikunci upstream.

## Tim kerja

Charter mendefinisikan tiga wilayah: CORE (mesin Rust), APP (Android), dan PLATFORM (CI, kontrak, oracle, QA dan rilis). Penjaga kepemilikan menegakkan prefix branch untuk agen; branch tanpa prefix agen diperlakukan sebagai pekerjaan manusia/bebas.
