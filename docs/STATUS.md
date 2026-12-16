# Status StatForge

> Dibuat otomatis oleh `scripts/status.sh` pada 2026-12-16 UTC. Nilai yang tak tersedia ditandai eksplisit.

| Area | Bukti progres |
|---|---|
| CORE | Belum ada `docs/progress/core.md` |
| APP | Belum ada `docs/progress/app.md` |
| PLATFORM | [`docs/progress/platform.md`](progress/platform.md) |

## Ringkasan per area

### CORE

Belum ada progres terdokumentasi untuk area ini.

### APP

Belum ada progres terdokumentasi untuk area ini.

### PLATFORM

# Progres PLATFORM

## Fase aktif: katalog metode/oracle menunggu CORE (#24); status/rilis siap secara struktural

- **Audit awal (2026-12-16):** `git status --short --branch`, `git log -1 --oneline`, `git fetch --all --prune`, `ls -la`. Hasil: branch aktif `arena/32cd5bad-statistik-sikikaaaa`, commit dasar `aea995c Initial commit`, remote `origin/main` setara, hanya `LICENSE` sebelum perubahan; tidak ditemukan Rust/Cargo, R, Android/Gradle, atau actionlint di PATH.
- **Prompt disimpan:** master prompt lengkap disalin ke `docs/prompts/03-AGEN-3-PLATFORM-ci-qa-rilis.md`; Bagian A disalin verbatim ke `docs/CHARTER.md`.
- **Publikasi:** PR #2 (fondasi), #4 (dataset operation contract), #5/#7/#10 (status/traceability), #6 (ELF regression), #9 (license policy), #11 (history/profile contract), #12 (status merge #11), #13 (status issue #8), #15 (profile kind semantics), #16 (temporal profile fixture), #17/#19 (status/traceability), #18 (numeric constant/category overflow), dan #20 (status method catalog), #21 (status merge record), #22/#23 (release gates/status), dan #25 (method catalog/oracle blocker record) lulus check `validate` dan di-merge ke `main` (`eb9c9fba`, `392a5eb`, `6ec9e1e`, `b7d6945`, `94c223d`, `9826e12`, `30e83de`, `aa8be7b`, `cfb18c7`, `15f7725`, `b64bc12`, `7a85f1e`, `8358e24`, `12e35ea`, `d2492f9`, `ca4963b`, `d6585d1`, `e3bbb3f`, `51e34b2`, `18a6b96`), 2026-12-16.
- **Fondasi:** workflow penjaga, allowlist, pemindai secret/ukuran, pemeriksa Charter/skema, 12 skema kontrak saat ini, skrip alignment ELF, dokumen CI dan status telah ditambahkan.
- **Regression alignment di CI:** `qa/guard-tests/test_elf_alignment.py` mengompilasi ELF 16 KB/4 KB sementara dan memeriksa `.so` dalam APK ZIP fixture; ini menguji verifier secara berulang, bukan APK produksi.
- **License policy:** `deny.toml` dan ADR PLATFORM-0003 menetapkan allowlist persis Charter A.9 serta membatasi registry/Git sources. PR #9 lulus CI; pemeriksaan TOML/policy struktural masuk ke guard. `cargo deny check` belum dijalankan karena `rust-core` dan `Cargo.lock` tidak ada.
- **Penguatan QA kontrak:** `qa/contract-tests/test_contract_schemas.py` kini mencakup 13 tes schema-level untuk catalog, DatasetOperation, response history/profile, invariants revision/snapshot, mapping `dtype`/`measure` ke profile kind, dan error. Tes ini bukan pengganti validasi output mesin nyata.
- **Status katalog metode:** `scripts/count_methods.py` membaca payload nyata `list_methods()` melalui `STATFORGE_CATALOG_JSON`, menghitung status `implemented`/`planned`, dan menolak katalog malformed/status tak dikenal. `scripts/status.sh` menulis secara atomik agar input invalid tidak merusak status terakhir; tes mencakup count, error handling, dan perlindungan terhadap truncation. Karena belum ada katalog mesin, status reguler tetap jujur menyatakan hitungan unavailable.
- **Release readiness:** `docs/release/README.md` menetapkan gerbang Go/No-Go untuk build produk, audit dependency nyata, alignment APK 16 KB, signature/fingerprint, SHA-256, dan signing fallback; pembaruan merged via PR #22 (`e3bbb3f`), status merge dicatat di #23. Belum ada workflow rilis atau APK; daftar ini bukan bukti rilis.
- **Katalog dan oracle:** issue CORE #24 meminta `list_methods()` dan slot/options aktual untuk oracle fixtures. R native tidak ada; WebR 0.2.0 (npm, sementara di `/tmp`) berhasil menjalankan R 4.3.0 WASM `stats::t.test` untuk membuktikan fallback base-R dapat dieksekusi, tetapi bukan native R/CI atau perbandingan mesin. Tidak membuat fixture dengan request fields yang belum ditentukan.
- **Amendment response #8:** issue APP diformalkan menurut A.10; schema undo/redo, column profile (numeric/categorical/temporal), sparkline rules, serta contoh `E_REVISION_CONFLICT` masuk lewat PR #11 (`aa8be7b`), dan status/traceability diperbarui lewat PR #12 (`cfb18c7`). `validate` lulus. Issue #8 ditutup untuk definisi kontrak saja; issue CORE #14 kini meminta runtime/konformansi nyata. Repo masih belum memiliki source CORE.
- **Penguatan conformance:** PR #15 menambahkan schema column-profile yang menolak pasangan `dtype`/`measure` dengan `stats.kind` atau sparkline bin kind yang salah. PR #16 (`7a85f1e`) menambahkan temporal datetime dengan 20 bin; PR #18 (`12e35ea`) menambah contoh numeric konstan dan categorical 21 nilai (top 20 + other), dengan assertions bahwa top categories sama persis dengan sparkline bins. `validate` lulus. Ini tetap contract tests, bukan runtime tests.
- **Amendment dataset operation:** issue APP #3 diformalkan dengan label tiga agen; schema request/response, 13 contoh, revision/transaksi, dan `E_REVISION_CONFLICT` masuk ke `main` melalui PR #4. Issue #3 ditutup sebagai kontrak-definition selesai; CORE runtime tetap belum tersedia.
- **CI terbaru:** PR #6 menguji ELF fixture otomatis dan PR #9 menguji allowlist license; check `validate` keduanya lulus pada 2026-12-16.
- **Tes lokal (2026-12-16):** `PYTHONPATH=/tmp/arena-jsonschema python3 scripts/validate_repo.py` lulus (Charter byte-identik, 12 skema JSON lolos metaschema Draft 2020-12, seluruh contoh kontrak, operasi, history, profile, dan revision conflict lolos); `python3 -m unittest discover -s qa/guard-tests -v` lulus 16 tes guard (termasuk parser status katalog, allowlist lisensi dan kompilasi fixture C ELF 16 KB/4 KB serta APK fixture) dan `python3 -m unittest discover -s qa/contract-tests -v` lulus 13 tes; uji allow/deny guard sesuai harapan; `bash -n scripts/status.sh scripts/verify_elf_alignment.sh` lulus; PyYAML 6.0.5 parse workflow valid.
- **Actionlint:** tidak tersedia di PATH. Unduhan rilis v1.7.12 gagal saat HTTPS diarahkan ke `release-assets.githubusercontent.com` (akses host tersebut tidak tersedia di sandbox). Workflow menggunakan parser YAML terpin dan pemeriksaan struktur; actionlint belum diklaim lulus.

## Yang belum selesai / terhalang

CORE dan APP belum menyediakan implementasi atau build system. Karena itu bridge UniFFI, verifikasi `.so` 16 KB pada APK nyata, oracle diferensial mesin, kontrak terhadap output mesin, instrumentasi emulator, benchmark Rust dan rilis APK tidak dapat dibuktikan. Detail dan alternatif ada di `docs/blockers/platform.md`.

## Berikutnya

Issue CORE #14 terbuka untuk runtime history/profile dan #24 untuk katalog/slot method oracle-ready. Pantau keduanya serta perubahan source CORE/APP; saat katalog/runtime muncul, gunakan `STATFORGE_CATALOG_JSON`, cek schemas, bentuk fixture oracle dari request fields nyata, lalu aktifkan workflow/harness. Sampai itu, jangan mengklaim output runtime.

## Katalog metode

Belum tersedia: mesin dan katalog metode belum ada.

## Oracle

Belum ada laporan oracle.

## Isu terbuka per label

- `for:core`: 2
- `for:app`: 0
- `for:platform`: 0
