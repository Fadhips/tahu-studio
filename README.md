![Tahu Studio — Rekam layar, atur adegan, mulai siaran](assets/banner.png)

<p align="center">
  <a href="https://github.com/Fadhips/tahu-studio/releases/latest"><strong>Unduh installer Linux Mint</strong></a> ·
  <a href="#pratinjau">Pratinjau</a> ·
  <a href="#perbandingan">Perbandingan</a> ·
  <a href="docs/PANDUAN.md">Panduan lengkap</a>
</p>

**Tahu Studio** adalah aplikasi siaran dan perekaman layar berbahasa Indonesia untuk Linux X11. Susun jendela game dan webcam di satu kanvas, pilih mikrofon eksternal, lalu rekam ke MKV atau kirim siaran ke server RTMP/RTMPS.

Kode aplikasi ditulis dalam Rust. GTK 3 dan Cairo menangani antarmuka dan komposisi, sedangkan FFmpeg menangani encoding. Versi 0.4.0 menargetkan Linux Mint 22.2 Cinnamon X11 pada Intel/AMD 64-bit.

## Pratinjau

Tangkapan layar asli ketika merekam jendela pola fraktal. Garis merah menandai sumber yang dipilih dan tidak muncul dalam rekaman.

[![Tahu Studio merekam jendela pada kanvas 16:9 dengan mixer audio aktif](assets/preview.png)](assets/preview.png)

<details>
<summary><strong>Lihat mode vertikal 9:16 untuk TikTok LIVE</strong></summary>

![Kanvas 9:16 dengan opsi Isi kanvas](assets/vertikal.png)

</details>

## Instalasi

Unduh [tahu-studio_0.4.0_amd64.deb](https://raw.githubusercontent.com/Fadhips/tahu-studio/refs/heads/downloads/v0.4.0/tahu-studio_0.4.0_amd64.deb). Buka terminal di folder unduhan dan jalankan

```bash
sudo apt install ./tahu-studio_0.4.0_amd64.deb
```

Buka **Tahu Studio** dari menu aplikasi. Jika sebelumnya memakai Sora Studio, APT akan mengganti paket `sora-live`. Rekaman lama tetap di `~/Videos/Sora`, sedangkan rekaman baru masuk ke `~/Videos/Tahu`.

## Mulai siaran pertama

1. Pilih **Vertikal 9:16 → Eco** untuk mencoba 720 × 1280 pada 24 fps. Pilih **Horizontal 16:9** bila ingin mempertahankan bidang game yang lebar.
2. Di **+ Sumber**, pilih **Monitor** atau **Game / Jendela**. Untuk game, gunakan mode jendela atau tanpa bingkai. Tambahkan **Webcam** sebagai lapisan kedua. Seret sudut merah untuk mengubah ukurannya.
3. Di **Mixer audio**, klik **Perangkat** di setiap kanal. Pilih output yang memutar audio game dan mikrofon yang ingin direkam. Centang kedua kanal untuk mengaktifkannya.
4. Klik **Mulai rekaman**, kemudian **Berhenti** dan **Buka rekaman**. Periksa audio, area potongan, dan informasi pribadi yang terlihat.
5. Untuk siaran, buka **Pengaturan** dan isi URL server serta kunci siaran dari platform tujuan. Gunakan RTMPS jika tersedia. **Mulai streaming** langsung mengirim video. Periksa penerimaan di platform tujuan.

> Jangan menaruh stream key di repositori, laporan masalah atau screenshot. Akses TikTok LIVE dan kunci siaran bergantung pada akun.

## Perbandingan

| Kebutuhan | Tahu Studio 0.4.0 | OBS Studio resmi | TikTok LIVE Studio |
|---|---|---|---|
| Linux Mint | Paket .deb untuk X11 amd64 | Mendukung Linux, termasuk sumber PipeWire untuk Wayland | Tidak ada paket Linux resmi yang kami temukan |
| Tujuan siaran | RTMP/RTMPS dengan URL dan kunci | Banyak layanan dan server kustom | TikTok LIVE dengan akun yang memenuhi syarat |
| Tata letak | Preset 9:16 dan 16:9 | Resolusi kanvas dan output dapat diatur | Mode potret dan lanskap |
| Sumber game | Jendela X11 via XComposite | Game Capture di Windows, sumber layar atau jendela di Linux | Sumber game dan layar pada sistem yang didukung |
| Adegan | Maksimal 5 adegan, 5 lapisan per adegan, berlaku per sesi | Koleksi adegan tersimpan dan transisi | Adegan dan tata letak untuk siaran TikTok |
| Audio | Dua kanal dengan pilihan perangkat, volume, dan meter | Mixer multisumber, filter, perutean multitrack | Audio sistem dan mikrofon dengan kontrol bawaan |
| Interaksi TikTok | Gunakan LIVE Center terpisah | Melalui layanan atau integrasi tambahan | Chat dan interaksi TikTok terintegrasi |
| Rekaman dan ekstensi | Rekam MKV atau siaran, satu per satu. Tidak memuat plugin OBS | Rekaman dan siaran bersamaan, plugin dan skrip | Fitur berpusat pada ekosistem TikTok |
| Lisensi | GPL-2.0-only | GPL versi 2 atau lebih baru | Proprietary |

**Pilih Tahu Studio** jika Anda ingin menyiapkan siaran dari Mint X11 dengan dua kanal audio. **Pilih OBS Studio** untuk proyek berulang, filter audio, plugin atau rekaman sambil live. **Pilih TikTok LIVE Studio** jika interaksi langsung dengan penonton TikTok lebih penting dan perangkat Anda didukung.

Belum ada pengukuran CPU, RAM, atau frame yang hilang pada perangkat dan adegan yang sama untuk ketiga aplikasi. Ukuran installer Tahu Studio tidak mencakup dependensi sistem. Dukungan TikTok dapat berbeda menurut wilayah, versi dan akun.

Rujukan resmi · [OBS Studio](https://obsproject.com/) · [Sumber OBS](https://obsproject.com/kb/sources-guide) · [Kode dan lisensi OBS](https://github.com/obsproject/obs-studio) · [TikTok LIVE Studio](https://www.tiktok.com/studio/download) · [Pusat bantuan TikTok LIVE](https://support.tiktok.com/en/live-gifts-wallet/tiktok-live/what-is-tiktok-live)

## Batasan dan pengujian

- Gunakan sesi X11. Tangkapan jendela tidak menggunakan hook Vulkan/OpenGL. Game fullscreen eksklusif bisa tampil hitam. Sumber monitor menangkap semua yang terlihat di monitor tersebut.
- Saat dibuka, aplikasi menguji VAAPI dan Intel QSV jika perangkat tersedia. Jalur cadangan memakai x264 pada CPU. Mengubah komposisi tetap memakai CPU.
- Tes pengembangan berjalan di Debian 13 dengan Xvfb, webcam sintetis, audio virtual, dan server RTMP lokal. Perangkat fisik Intel, Linux Mint dan siaran TikTok publik belum diuji langsung.

## Kompilasi dan lisensi

Pasang Rust 1.85 atau lebih baru, Cargo, build-essential dan [dependensi sistem](package/DEBIAN/control). Jalankan dari akar repo.

```bash
cargo test --locked
cargo build --release --locked
make deb
```

Installer dibuat satu direktori di atas repo. [Panduan](docs/PANDUAN.md) menjelaskan uji RTMP lokal dan penanganan masalah perangkat.

Tahu Studio mengadaptasi modul skala sumber dan fader audio dari [OBS-Studio-Rust](https://github.com/obs-rust/obs-studio/tree/6e9706fa87a6b5eaa798cda101ebfca714b5f21a). Proyek independen ini tidak berafiliasi dengan OBS Project atau TikTok. Lihat [GPL versi 2](LICENSE) dan [atribusi](NOTICE).
