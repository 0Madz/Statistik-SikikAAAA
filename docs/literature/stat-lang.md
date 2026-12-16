# `stat-lang` — subset C1 yang benar-benar diparse

**Status:** parser awal saja. Bahasa skrip penuh/kompatibilitas produk belum diklaim.

Satu pemanggilan `run_script` menerima tepat satu baris/perintah non-komentar. Nama kolom harus cocok persis dengan nama pada dataset aktif. Perintah yang salah sintaks, tidak didukung, atau meminta metode yang masih `planned` menghasilkan error JSON; parser tidak mencoba menebak maksudnya.

## Stata (`.do`)

- Ringkasan: `summarize x y` atau `sum x y` → `general.descriptives.summary`.
- OLS: `regress y x1 x2` atau `reg y x1 x2` → `general.reg.ols`, konstanta disertakan.
- Baris komentar yang didukung: diawali `*` atau `//`.

## SPSS (`.sps`)

- Ringkasan: `DESCRIPTIVES VARIABLES=x y.`
- OLS: `REGRESSION /DEPENDENT y /METHOD=ENTER x1 x2.`
- Baris komentar yang didukung: diawali `*`.

## EViews (`.prg`)

- Ringkasan: `show x.stats`.
- OLS: `equation eq1.ls y c x1 x2`; token `c` memilih konstanta dan tidak menjadi prediktor.
- Baris komentar yang didukung: diawali apostrof atau `rem `.

## Batasan

Belum ada parsing multi-perintah, ekspresi `if`/filter, pembobotan, lag/series expression, transformasi, estimasi selain OLS, syntax macro, model command, atau eksekusi batch. Input dataset kosong atau variabel non-numerik tidak menghasilkan kalkulasi palsu: validasi/mesin metode mengembalikan galat manusiawi.
