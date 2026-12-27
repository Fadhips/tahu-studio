# Tahu Studio 0.4.0

Studio siaran untuk Linux Mint 22.2 Cinnamon X11, amd64. Nama paket berubah dari sora-live menjadi tahu-studio. APT mengganti paket lama saat instalasi. Pilihan perangkat audio lama tetap dibaca jika belum ada pilihan baru. Rekaman lama tetap berada di ~/Videos/Sora. Seluruh kode aplikasi menggunakan Rust. GTK 3, X11, XComposite, Cairo, PulseAudio atau PipeWire-Pulse, dan FFmpeg adalah dependensi sistem.

## Instalasi

Tutup Sora Studio atau Tahu Studio. Buka terminal di folder installer dan jalankan

    sudo apt install ./tahu-studio_0.4.0_amd64.deb

Buka Tahu Studio dari menu aplikasi atau ketik tahu-studio. Untuk menghapus jalankan sudo apt remove tahu-studio. Berkas rekaman tetap ada.

## Mulai dengan adegan Gameplay

1. Jalankan game dalam mode windowed atau borderless di Cinnamon X11. Pilih Gameplay di panel Adegan. Semua adegan mulai kosong setiap membuka aplikasi. Maksimal lima adegan dan lima sumber video per adegan.
2. Tekan + Sumber, pilih Game / Jendela, pilih judul jendela dan tekan Tambahkan ke adegan. Jika game baru dijalankan, klik kembali tombol Game / Jendela untuk memperbarui pilihan. XComposite menangkap jendela yang dipilih sekalipun terhalang. Game yang diminimalkan, memakai fullscreen eksklusif atau melewati kompositor bisa membeku atau hitam. Tidak ada hook Vulkan/OpenGL. Jika jendela ditutup, hapus sumber lalu pilih lagi.
3. Untuk merekam satu layar penuh, pilih Monitor dan nama layar. Sumber ini merekam seluruh isi monitor tersebut, termasuk notifikasi dan Tahu. Minimalkan Tahu atau pindahkan ke monitor lain untuk mencegah pengulangan preview. Kursor sistem X11 tidak disertakan.
4. Pilih + Sumber lagi lalu Webcam dan perangkat /dev/video yang mendukung 640×480. Jika gagal, tutup aplikasi kamera lain dan coba perangkat video lain. Kamera menjadi overlay jika ditambahkan setelah game. Kamera dapat tetap aktif saat Preview dimatikan. Untuk melepasnya sembunyikan atau hapus sumber kamera.
5. Pilih sumber untuk memindahkan dengan menyeret. Seret sudut merah atau gunakan roda mouse untuk mengubah ukuran. Pas memuat seluruh gambar dan Isi kanvas memangkas sisi. Gunakan panah untuk menata lapisan, tombol lingkaran untuk menampilkan atau menyembunyikan, dan minus untuk menghapus. Garis merah hanya di editor. Klik adegan lain untuk memotong langsung ke adegan tersebut, termasuk saat live. Adegan kosong menghasilkan video hitam. Sumber webcam perlu waktu inisialisasi saat berpindah.
6. Aktifkan Audio desktop dan Mikrofon di Mixer audio. Klik Perangkat pada masing-masing kanal dan tekan Terapkan. Untuk Audio desktop, pilih output yang memutar suara game. Untuk Mikrofon, pilih input USB, headset atau mikrofon internal. Tahu tidak mengubah output aplikasi lain. Gerakkan penggeser volume dan lihat level hijau. Kedua jalur mati saat aplikasi dibuka. Gunakan headphone agar mikrofon tidak memungut kembali suara speaker.
7. Pilih Vertikal 9:16 dan Eco 720×1280 24 fps 2,2 Mbps untuk TikTok. Alternatif Ultra Lite 540×960 20 fps 1,5 Mbps atau Lancar 720×1280 30 fps 3 Mbps. Horizontal menukar lebar dan tinggi. Profil otomatis menguji VAAPI dan Intel QSV pada /dev/dri/renderD128 ketika tersedia, lalu memilih x264 bila tes gagal. Pilih CPU di Pengaturan bila driver bermasalah. Encoding bisa menggunakan GPU, komposisi gambar tetap menggunakan CPU.
8. Uji Mulai rekaman dan Berhenti. Buka rekaman membuka ~/Videos/Tahu. Periksa framing, audio dan sinkronisasi sebelum siaran. Rekaman MKV dan streaming tidak berjalan bersamaan.
9. Di Pengaturan tempel URL server dan Stream Key secara terpisah, klik di luar panel. Kunci tidak ditulis ke disk oleh Tahu. Tutup halaman kredensial, bersihkan riwayat papan klip, cek preview dan privasi monitor. Gunakan RTMPS jika disediakan. RTMP biasa tidak terenkripsi. Mulai streaming langsung mengirim video. Periksa penerimaan dan status publik di TikTok LIVE Center dari perangkat lain. Klik Berhenti dan akhiri juga di TikTok bila perlu. Tidak ada koneksi ulang otomatis.

## Perangkat audio

Sambungkan perangkat lalu klik Perangkat → Muat ulang jika daftar sudah terbuka. Pilihan Default sistem menggunakan perangkat standar saat kanal diaktifkan. Pilihan tersimpan secara terpisah di $XDG_CONFIG_HOME/tahu-studio atau ~/.config/tahu-studio. Menerapkan pilihan saat kanal aktif memulai ulang tangkapan kanal itu, sehingga dapat terdengar jeda singkat. Matikan kanal sebelum mencabut perangkat untuk menghindari pengalihan otomatis oleh sistem audio.

Jika indikator Gagal muncul, sambungkan kembali perangkat atau pilih perangkat lain, tekan Terapkan lalu centang kanal. Mikrofon jack 3,5 mm bisa memakai input analog yang sama dengan mikrofon internal. Pilih port yang sesuai di pengaturan Suara Linux Mint bila keduanya muncul sebagai satu perangkat. Mikrofon Bluetooth mungkin memerlukan profil headset. Gunakan rekaman lokal untuk mengecek suara sebelum live.

## Kode dan pengujian

Tahu Studio mengadaptasi modul skala sumber dan fader audio dari OBS-Studio-Rust. Antarmuka GTK, kompositor, pengambilan X11 dan sistem output dikembangkan khusus. Tidak memuat plugin atau profil OBS. Lihat NOTICE dan LICENSE.

Pasang dependensi di package/DEBIAN/control, build-essential, Rust 1.85 atau lebih baru dan Cargo. Dari akar repositori jalankan

    cargo build --release --locked
    cargo test --locked
    cargo test --locked -- --ignored
    make deb

Tes opsional terakhir menjalankan penerima RTMP loopback di port 19491 dan menyimpan FLV sintetis di /tmp. FFmpeg penerima bisa melaporkan I/O error saat pengirim menutup koneksi. Periksa hasil ffprobe. Pengujian pengembangan menggunakan Debian 13, Xvfb, jendela video tertutup, perangkat suara virtual, data kamera sintetis dan RTMP lokal. Belum diuji langsung dengan Mint, webcam fisik, GPU Intel atau server TikTok. Target FPS keluaran tidak menjamin setiap frame sumber unik saat sistem sibuk. Belum ada benchmark perbandingan dengan OBS.
