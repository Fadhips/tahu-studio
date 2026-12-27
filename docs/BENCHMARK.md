# Perbandingan Tahu Studio, OBS Studio dan TikTok LIVE Studio

## Ukuran dan performa

| Metrik | Tahu Studio 0.4.0 | OBS Studio 32.2.2 resmi | TikTok LIVE Studio |
|---|---:|---:|---:|
| Unduhan | 228,5 kB | 134,3 MB | 3,8 MB untuk pengunduh awal¹ |
| Isi paket setelah diekstrak | 0,56 MB | 338,65 MB | Belum terukur¹ |
| CPU saat preview | 10,99% | 55,54% | — |
| RAM saat preview (PSS) | 36,89 MiB | 197,77 MiB | — |
| CPU saat merekam | 46,67% | 89,35% | — |
| RAM saat merekam (PSS) | 100,25 MiB | 224,18 MiB | — |
| Estimasi ukuran rekaman per jam² | 1,06 GB | 1,03 GB | — |
| Format uji | 720p24, x264 | 720p24, x264 | Tidak diuji di Linux |

Pada uji rekam ini, Tahu memakai sekitar **48% lebih sedikit waktu CPU** dan **55% lebih sedikit RAM PSS** dibanding OBS. Ukuran video per jam hampir sama karena target bitrate keduanya sama.

**Cara membaca angka.** Median tiga ulangan pada mesin virtual Debian 13, dengan satu sumber bergerak dan preview aktif. CPU 100% berarti satu inti logis penuh. RAM PSS membagi biaya memori yang digunakan bersama secara proporsional. Proses pendamping ikut dihitung. Ukuran kedua paket Linux tidak mencakup dependensi yang dipasang terpisah.

**Batas perbandingan.** OBS memakai perender grafis perangkat lunak llvmpipe di mesin ini. Tahu memperbarui preview tanpa rekaman pada target 12 fps, sedangkan OBS memakai 24 fps. Hasil ini tidak mewakili laptop dengan GPU aktif, beban bermain game, atau siaran melalui internet.

¹ [FileHorse](https://www.filehorse.com/download-tiktok-live-studio/) mencantumkan pengunduh Windows v0.0.1 dan kebutuhan ruang 1 GB. Ukuran unduhan aplikasi lengkap dan penggunaan CPU/RAM TikTok belum terverifikasi. Tanda — berarti data tidak tersedia.

² Proyeksi dari median laju data enam rekaman singkat dengan pola uji bergerak dan audio senyap, tiga rekaman per aplikasi. Ukuran aktual bergantung pada konten dan pengaturan encoder.


## Apa yang diukur

- Tahu Studio 0.4.0 amd64 dan paket Ubuntu 24.04 x86-64 resmi OBS Studio 32.2.2. Versi OBS ini dipilih karena Ubuntu 24.04 adalah basis Linux Mint 22.2. Proses dijalankan di Debian 13 x86-64 dengan pustaka kompatibel. Pengujian tidak memakai fork OBS Rust atau paket OBS dari Debian.
- CPU virtual Intel Xeon Platinum 8573C, kuota CPU setara dua inti, Xvfb, Mesa llvmpipe, tanpa GPU fisik. OBS memakai EGL/X11 dengan dua thread llvmpipe. Driver kamera, mikrofon, dan audio desktop tidak diaktifkan. Kedua aplikasi menghasilkan trek AAC stereo senyap.
- Satu sumber layar bergerak 1280 × 720 dari FFplay dengan pola `testsrc2=size=1280x720:rate=24`, tanpa webcam, filter, overlay, atau browser source. Tahu memakai monitor X11 dan OBS memakai Display Capture XSHM. Preview terlihat pada kedua aplikasi. Ukuran panel preview bawaan berbeda.
- Rekaman lokal MKV, 1280 × 720, 24 fps, H.264 x264 ultrafast, zerolatency, tiga thread, video 2.200 kbps, AAC 48 kHz 128 kbps. Tahu memakai batas bitrate dan buffer 4.400 kbit, OBS CBR dengan buffer 2.200 kbit. Pengaturan bukan salinan persis satu sama lain.
- Tiga siklus per aplikasi, Tahu dahulu kemudian OBS. Tiap siklus terdiri dari empat detik preview, dua detik pemanasan setelah rekaman dimulai, lalu sepuluh detik pengukuran. Rekaman dihentikan di antara ulangan. Ini uji singkat tanpa pengujian suhu atau kestabilan jangka panjang.
- Sampel tiap 250 ms melalui psutil. Untuk setiap interval, CPU dihitung dari selisih waktu CPU user + sistem dibagi waktu nyata. PSS dan RSS adalah rata-rata sampel dalam interval. Ringkasan menggunakan median dari ketiga interval. RSS dapat menghitung memori bersama lebih dari sekali. Pengukuran mencakup proses aplikasi beserta anaknya, tanpa Xvfb, FFplay, server suara atau desktop.
- FPS yang disetel menyatakan target. File yang berisi 24 frame setiap detik tetap bisa memuat gambar berulang. Angka ini tidak mengukur latensi atau kelancaran yang dirasakan penonton.

## Verifikasi rekaman

FFprobe mengonfirmasi H.264, 1280 × 720, 24 fps dan AAC 48 kHz pada keenam MKV. Pemeriksaan visual pada detik keempat memastikan pola uji terlihat di setiap rekaman.

| Aplikasi | Durasi (detik) | Jumlah paket video | Laju data berkas (kbps) |
|---|---|---|---|
| Tahu Studio | 12,141 / 12,221 / 12,141 | 290 / 292 / 290 | 2.360 / 2.354 / 2.356 |
| OBS Studio | 12,138 / 12,167 / 12,159 | 291 / 292 / 291 | 2.292 / 2.278 / 2.286 |

Proyeksi GB per jam = median kbps × 3.600 ÷ 8.000.000. Log OBS mencatat 6, 2, dan 1 frame terlambat dirender dari 295, 296, dan 295 percobaan. Tahu belum menyediakan penghitung sejenis, sehingga tidak ada perbandingan frame hilang.

## Paket dan penyimpanan

| Berkas | Ukuran unduhan (byte) | Total berkas biasa dalam paket (byte) |
|---|---:|---:|
| [Tahu Studio 0.4.0](https://github.com/Fadhips/tahu-studio/releases/tag/v0.4.0) | 228.476 | 561.807 |
| [OBS Studio 32.2.2 Ubuntu 24.04](https://github.com/obsproject/obs-studio/releases/tag/32.2.2) | 134.324.516 | 338.654.309 |

Satuan ukuran paket memakai basis 1.000. RAM memakai MiB (1.048.576 byte). Paket OBS menyertakan `libcef.so` sebesar 233.364.336 byte untuk fitur browser. Tahu tidak memiliki fitur itu dan memerlukan FFmpeg dari sistem. Selisih ukuran paket tidak menunjukkan selisih kecepatan. Ruang tambahan yang diperlukan APT dipengaruhi pustaka yang sudah ada.

Untuk memeriksa berkas .deb yang telah diunduh, ganti nama berkas sesuai paket.

```bash
file=tahu-studio_0.4.0_amd64.deb
stat -c %s "$file"
dpkg-deb --fsys-tarfile "$file" | tar -tvf - | awk '/^-/ {n+=$3} END {print n}'
sha256sum "$file"
```

SHA-256 paket yang diuji

```text
7fda55e5550d6d8254ef6c632422aae83e8842432e453e0b5363dd5387278a3f  tahu-studio_0.4.0_amd64.deb
b6557ca2059287210332accc94c267094050489cffffc5c832e746e3a418dab0  OBS-Studio-32.2.2-Ubuntu-24.04-x86_64.deb
```

## TikTok LIVE Studio

Tidak ada versi Linux resmi yang ditemukan di [halaman unduhan TikTok](https://www.tiktok.com/studio/download). Entri FileHorse tanggal 7 Mei 2026 mencantumkan `tiktok_live_studio_downloader-v0.0.1.exe` dan RAM minimum 8 GB untuk siaran umum. RAM minimum adalah spesifikasi komputer, bukan pemakaian proses. Angka katalog bisa berubah dan tidak menggantikan pengujian Windows.

## Hasil setiap ulangan

| Aplikasi | Mode | Ulangan | CPU per inti | RAM PSS | RAM RSS |
|---|---|---:|---:|---:|---:|
| Tahu | Preview | 1 | 10,74% | 34,51 MiB | 70,17 MiB |
| Tahu | Rekam | 1 | 49,95% | 99,86 MiB | 149,45 MiB |
| Tahu | Preview | 2 | 11,74% | 36,89 MiB | 72,31 MiB |
| Tahu | Rekam | 2 | 44,15% | 102,26 MiB | 151,84 MiB |
| Tahu | Preview | 3 | 10,99% | 40,24 MiB | 74,62 MiB |
| Tahu | Rekam | 3 | 46,67% | 100,25 MiB | 149,22 MiB |
| OBS | Preview | 1 | 55,54% | 185,46 MiB | 229,09 MiB |
| OBS | Rekam | 1 | 89,35% | 224,18 MiB | 281,35 MiB |
| OBS | Preview | 2 | 56,14% | 197,77 MiB | 241,58 MiB |
| OBS | Rekam | 2 | 90,11% | 224,61 MiB | 281,45 MiB |
| OBS | Preview | 3 | 53,15% | 208,30 MiB | 252,11 MiB |
| OBS | Rekam | 3 | 86,69% | 222,07 MiB | 279,41 MiB |

[Unduh data CSV](benchmark.csv) · [Kembali ke fitur dan kompatibilitas](../README.md#fitur-dan-kompatibilitas)
