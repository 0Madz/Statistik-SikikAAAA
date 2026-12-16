# Catatan metode C1: deskriptif, OLS, dan korelasi

**Status riset:** rumus fondasi ditulis; sitasi akademis/DOI belum diverifikasi terhadap Crossref/OpenAlex atau sumber jurnal. Dokumen ini bukan klaim validasi oracle. Sebelum C3–C5, tiap sitasi dan koreksi metode harus diverifikasi sesuai master prompt.

## Deskriptif ringkas (`general.descriptives.summary`)

- Analisis memakai nilai numerik finite yang tidak hilang; `null`, `NaN`, dan ±Inf tidak masuk hitungan. Dataset CSV/TSV saat ini hanya menganggap sel kosong, `NA`, `NaN`, atau `N/A` sebagai missing saat impor.
- Mean: `x̄ = Σxᵢ/n`. SD sampel: `s = sqrt(Σ(xᵢ−x̄)²/(n−1))`.
- Median dan kuartil memakai interpolasi linear pada posisi `p(N−1)` setelah urutan naik; IQR = Q3−Q1.
- Skewness memakai Fisher–Pearson terkoreksi untuk sampel kecil; kurtosis adalah excess kurtosis terkoreksi. SE skewness/kurtosis hanya diberikan saat ukuran sampel memenuhi rumusnya.
- CI mean 95%: `x̄ ± t(0.975,n−1) s/sqrt(n)`. Kuantil t dihitung numerik lewat fungsi beta tak lengkap; tidak diganti aproksimasi normal.
- `n=0` menghasilkan `null` untuk statistik tak terdefinisi dan catatan; `n=1` tidak memaksakan SD atau CI.

## OLS (`general.reg.ols`)

- Model dasar `y = Xβ + ε`, konstanta disertakan secara default. Estimasi memakai QR Householder; kolinearitas sempurna dilaporkan sebagai `E_SINGULAR_MATRIX`, bukan koefisien palsu.
- Baris dengan missing pada outcome atau salah satu prediktor dikeluarkan secara listwise, jumlahnya masuk `warnings` dan notes.
- Kovarians konvensional memakai `s²(X'X)⁻¹`, dengan `s² = SSE/(n−p)`. T dua sisi dan CI 95% memakai distribusi Student-t dengan `n−p` derajat bebas.
- Model berkonstanta memakai TSS terpusat; model tanpa konstanta memakai TSS tak-terpusat untuk R². Adjusted R² menggunakan jumlah observasi dan derajat bebas model terkait.
- HC0–HC4, VIF, Durbin–Watson, Breusch–Pagan/White, profil SPSS/Stata, serta diagnostik lain **belum** diimplementasikan; katalog tidak mengklaim dukungannya.

## Korelasi Pearson (`general.corr.pearson`)

- Korelasi dihitung dari pasangan lengkap `n` dengan `r = Σ[(x−x̄)(y−ȳ)] / sqrt(Σ(x−x̄)² Σ(y−ȳ)²)`; pasangan missing/non-finite dikeluarkan secara pairwise. Skala tiap vektor dinormalisasi sebelum menghitung momen agar perubahan unit tidak menimbulkan overflow/underflow pada rentang praktik yang diuji di source.
- Untuk `n>2`, p-value dua sisi menggunakan `t = r sqrt((n−2)/(1−r²))`, `df=n−2`; pada `n≤2`, p-value adalah `null`. Nilai `r=±1` menghasilkan p-value batas 0 pada kalkulasi floating-point.
- Variabel konstan atau kurang dari dua pasangan valid menghasilkan error, bukan angka rekaan.

## Korelasi Spearman (`general.corr.spearman`)

- Nilai seri menerima average ranks; kemudian Pearson dihitung atas peringkat. Missing/non-finite tetap dikeluarkan secara pairwise.
- p-value memakai pendekatan t dua sisi `df=n−2`; ini aproksimasi untuk peringkat (terutama dengan ties), bukan p-value exact. `n≤2` menghasilkan `null`; statistik deskriptif koefisien tidak menyiratkan uji exact.

## Profil C1

Untuk empat metode yang saat ini berstatus `implemented` (summary, OLS, Pearson, Spearman), profil `neutral`, `spss`, `stata`, `eviews`, dan `smartpls` diteruskan ke hasil; belum ada saklar konvensi khusus software yang diaktifkan. Jangan menafsirkan `profiles_supported` sebagai bukti kesetaraan seluruh konvensi produk.

## Sitasi

| Topik | Sitasi/DOI | Status verifikasi |
|---|---|---|
| Formula deskriptif, Student-t, dan QR least squares | Belum ditambahkan | `verified: false` — audit sumber akademik belum dilakukan |
| OLS dan kovarians konvensional | Belum ditambahkan | `verified: false` — audit sumber akademik belum dilakukan |
| Korelasi Pearson/Spearman dan pendekatan inferensi | Belum ditambahkan | `verified: false` — audit sumber akademik belum dilakukan |
