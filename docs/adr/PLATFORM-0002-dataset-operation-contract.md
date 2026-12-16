# PLATFORM-0002: kontrak operasi dataset v1

- **Status:** schema/proposal amendment merged melalui PR #4; implementasi runtime masih tugas CORE.
- **Tanggal:** 2026-12-16.
- **Issue:** [#3 — Specify DatasetOperation JSON contract](https://github.com/0Madz/Statistik-SikikAAAA/issues/3), diformalkan sebagai amendment berlabel tiga agen.

## Konteks

Charter A.7.1 menetapkan `dataset_apply(dataset_id, op_json)` dan menyebut operasi yang didukung, tetapi belum membekukan payload, respons, aturan revision, atau transaksi. APP meminta bentuk yang dapat digunakan Data Studio tanpa menebak. Charter A.10 mensyaratkan perubahan kontrak bersifat aditif dan dilacak sebagai amendment. Dokumen Charter salinan Bagian A tidak diubah.

## Keputusan yang diajukan

Schema turunan di `contracts/v1/dataset-operation.schema.json` menetapkan satu JSON object dengan `contract: "1.0"`, `op`, `expected_revision`, dan `args`. `op` adalah salah satu dari 13 operasi yang tercantum di A.7.1: `compute`, `recode`, `filter`, `split`, `weight`, `set_measure`, `set_value_labels`, `set_user_missing`, `edit_cell`, `rename`, `drop_column`, `sort`, atau `make_dummies`. Contoh payload untuk semuanya ada di `contracts/v1/examples/dataset-operations.json`.

`compute` dan `filter` menerima AST terbatas: referensi kolom/literal, operator unary/binary, atau pemanggilan fungsi allowlist. Ini bukan kode R/Python/SQL dan evaluator tidak boleh mengeksekusi string kode. Fungsi satu-argumen: `abs`, `sqrt`, `exp`, `ln`, `log10`, `lower`, `upper`, `trim`, `is_missing`; `round` menerima satu atau dua argumen; `concat` menerima satu atau lebih argumen string. Operator/fungsi tak dikenal ditolak; tipe operand yang salah menghasilkan `E_TYPE_MISMATCH`. Field JSON tambahan lain diabaikan agar konsumen v1 tetap forward-compatible.

`dataset-operation-result.schema.json` menetapkan respons: `contract`, `op`, `changed`, revision sebelum/sesudah, jumlah baris terdampak (null jika tidak berlaku), kolom terdampak, `dataset_info` terbaru, serta warning terstruktur.

## Semantik revision dan transaksi

1. Engine membandingkan `expected_revision` dengan revision dataset terkini **sebelum** mengubah state. Ketidakcocokan menghasilkan `E_REVISION_CONFLICT` dan `details` memuat revision harapan/aktual.
2. Setiap operasi divalidasi dan dieksekusi secara atomik. Kegagalan tidak mengubah data, metadata, revision, filter, atau undo/redo history.
3. Perubahan efektif menaikkan revision tepat satu, membuat satu unit undo, dan mengosongkan redo history. `dataset_info.revision` harus sama dengan `revision_after`.
4. Operasi yang menghasilkan state identik mengembalikan `changed:false`; revision tetap dan history tidak berubah.
5. Revision tidak pernah turun. Undo/redo yang benar-benar mengubah state masing-masing menaikkan revision satu; operasi baru yang mengubah state menghapus redo history.
6. `sort` selalu stabil dan mengurutkan row fisik beserta seluruh kolom. Filter tidak menghapus baris; nilai null pada predicate tidak disertakan dalam tampilan terfilter. `filter.expression:null` membersihkan filter.
7. `edit_cell.row_index` adalah indeks nol-based dalam urutan fisik dataset saat ini (setelah sort terakhir), bukan nomor baris tampilan yang telah difilter.
8. `make_dummies` menggunakan daftar `categories` berurutan eksplisit dan `new_names` pada posisi yang sama; daftar wajib sama panjang, nama target wajib unik/belum dipakai. Nilai teramati non-missing yang tidak tercantum ditolak. Baris dengan input system-missing menghasilkan null di seluruh dummy.
9. Recode dengan `unmatched:"keep"` mempertahankan nilai sumber untuk nilai yang tidak dipetakan; `"missing"` menghasilkan system-missing. `target_column` boleh sama dengan source untuk in-place atau nama baru yang belum dipakai.
10. `compute` membuat kolom baru (nama tidak boleh sudah dipakai), melakukan null propagation kecuali `is_missing`; pembagian nol atau hasil non-finite menjadi null dengan warning terstruktur, bukan NaN/Inf di JSON.
11. `split.columns` mengganti daftar variabel split secara atomik; daftar kosong membersihkan split dan tidak mengubah urutan baris. `weight.column:null` menghapus bobot; selain itu kolom harus numerik dan setiap bobot teramati harus finite serta positif.
12. `set_measure` hanya mengubah metadata. `set_value_labels` memakai key nilai unik; `replace` mengganti seluruh label dan `merge` menambah/mengganti key yang diberikan. `set_user_missing` tidak menerima system-missing null; `replace` mengganti, `merge` menggabungkan daftar nilai unik.

`E_REVISION_CONFLICT` ditambahkan secara aditif ke schema error. Implementasi runtime, pemetaan validasi domain ke error code, dan tes integrasi tetap tugas CORE; schema ini tidak menyiratkan bahwa operasi sudah tersedia.

## Konsekuensi

APP dapat membangun editor operasi dan conflict-refresh flow dengan kontrak yang jelas. CORE perlu mengimplementasikan satu transaksi dan menjaga aturan revision. Tidak ada evaluator kode arbitrer. Definition amendment telah digabungkan; issue #3 ditutup untuk pekerjaan kontrak. Artefak tetap turunan/additive dan tidak mengubah signature UniFFI. CORE masih perlu menerapkan runtime dan tes integrasi sesuai aturan revision di atas.
