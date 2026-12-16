# PLATFORM-0004: respons undo/redo dan profil kolom

- **Status:** schema turunan v1 merged dalam PR ini; issue amendment A.10 dari APP.
- **Tanggal:** 2026-12-16.
- **Issue:** [#8 — Define dataset history and column profile responses](https://github.com/0Madz/Statistik-SikikAAAA/issues/8).

## Konteks dan batas

Charter A.7.1 menetapkan signature `dataset_undo`, `dataset_redo`, dan `dataset_column_profile`, tetapi tidak membekukan JSON success response. Amendment ini hanya menentukan serialisasi response dan semantik snapshot; signature method, `DatasetInfo`, dan error envelope A.7.6 tidak berubah. Tidak ada perubahan pada salinan normatif `docs/CHARTER.md`.

## History response

`dataset-history-result.schema.json` digunakan untuk **kedua** method. `operation` adalah `undo` atau `redo`; response selalu memuat snapshot `dataset_info` terkini, `changed`, dan revision sebelum/sesudah.

- History yang berhasil mengubah state menaikkan revision tepat satu, memindahkan satu state pada stack undo/redo, dan menghasilkan `dataset_info.revision == revision_after`.
- Bila stack kosong atau operasi history tidak mengubah state, `changed:false`, revision tetap sama, dan response tetap membawa `dataset_info` terbaru.
- Operasi dilinearisasi di dalam lock/session mutation boundary. Karena signature tetap tidak menerima `expected_revision`, caller memakai `dataset_info.revision` dari respons untuk menyegarkan model UI sebelum operasi selanjutnya.
- Kegagalan memakai error JSON A.7.6; tidak ada success response parsial.

## Column profile response

`dataset-column-profile.schema.json` mendefinisikan `dataset_id`, revision snapshot, indeks/nama/tipe/measure kolom, `missing_count`, `n_unique`, `stats`, dan `sparkline_bins`.

- Profil dihitung dari satu snapshot immutable. APP boleh membuang hasil bila revision respons sudah stale dibanding dataset aktif.
- `missing_count` menghitung system-missing dan nilai yang ditandai user-missing. `n_unique`, statistik, dan bin hanya memakai nilai valid non-missing.
- `stats.kind` adalah `numeric` untuk measure scale dengan dtype f64/i64; `temporal` untuk measure scale date/datetime; selain itu `categorical` (termasuk bool dan measure nominal/ordinal pada angka).
- Numeric stats menggunakan sample standard deviation (n-1) dan kuartil Type 7. `min/max/mean/sd/median/q1/q3` dapat null bila tidak terdefinisi; sd null untuk kurang dari dua observasi. Nilai tak finite tidak pernah diserialisasi sebagai JSON number.
- Categorical stats memuat mode, sampai 20 kategori teratas, dan `other_count`. Urutan adalah count menurun lalu nilai dalam urutan alami tipe data; tie mode memakai nilai pertama dalam urutan itu. Label dari `value_labels` disertakan, atau null bila tidak ada.
- Numeric/temporal sparklines memakai 20 interval equal-width (termasuk bin kosong), satu bin untuk kolom konstan, dan array kosong untuk tanpa observasi valid. Bin memakai batas `[start,end)` kecuali bin terakhir yang inklusif pada `end`; jumlah count harus sama dengan jumlah nilai valid. Kategori memakai hingga 20 bin kategori plus satu bin `other` bila ada kategori tambahan; `stats.top_categories` sama dengan category sparkline bins, `other_count` sama dengan count bin `other`, dan total count sama dengan jumlah nilai valid. Category bins membawa `value`, `label`, dan `count`, agar UI tidak perlu menebak label.
- Untuk categorical columns, bila tidak ada nilai valid: `mode:null`, `top_categories:[]`, `other_count:0`, dan `sparkline_bins:[]`. Untuk numeric/temporal tanpa nilai valid, nilai statistik yang relevan null dan bins kosong. Date dikirim `YYYY-MM-DD`; datetime adalah RFC3339 dengan offset UTC `Z`.
- `stats` dan setiap bin memiliki discriminant `kind`; schema mengikat `kind` ke kombinasi `dtype`/`measure` (numeric scale → numeric, temporal scale → temporal, selain itu categorical; bin kategori juga dapat memakai `other`). Klien mengabaikan field tambahan. Semua objek schema mengizinkan properti tambahan untuk forward compatibility.

Contoh numeric biasa/konstan, categorical berlabel/kosong/lebih dari 20 kategori (top 20 plus `other`), temporal datetime bersparklines 20 bin, history yang berubah/no-op, dan `E_REVISION_CONFLICT` ada di `contracts/v1/examples/dataset-history-and-profiles.json`.

## Konsekuensi dan batas bukti

APP mempunyai shape response stabil untuk model UI/profil. CORE masih harus menghasilkan response sesuai schema dan menguji snapshot consistency, statistik/bin deterministik, serta undo/redo revision. Tes saat ini hanya memvalidasi JSON Schema dan contoh; belum ada Rust runtime yang dapat dibandingkan.
