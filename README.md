# Sepuluh Jari (Full Rust + egui)

Aplikasi desktop Windows native **100% Pure Rust** menggunakan **`eframe` / `egui`** untuk belajar mengetik 10 jari (*touch typing tutor*), direkonstruksi secara presisi berdasarkan analisis **REA (Reverse Engineer Anything)** terhadap perilaku, tata letak, palet warna, rumus penilaian, dan geometri tangan **RapidTyping 5.5**.

## Keunggulan Arsitektur Full Rust + egui

- **100% Pure Rust** — tanpa Node.js, tanpa Electron, tanpa WebView2, tanpa DLL tambahan (`WebView2Loader.dll` tidak diperlukan).
- **Single Native Executable** (`Sepuluh Jari.exe`) dengan rendering GPU hardware-accelerated (`glow` / OpenGL) pada 60 FPS yang sangat ringan dan responsif.
- **Audio Sintetis Native Win32** (`winmm.dll` `PlaySoundA` in-memory PCM WAV) untuk suara ketikan, spasi, kesalahan, perlambatan, dan notifikasi hasil tanpa ketergantungan file eksternal.

## Fitur Lengkap (Identik dengan RapidTyping 5.5)

- **Window Frameless Klasik (`45px` Dark Header + `7px` Frame Border)**
  - 3 tab ikon utama (*Current lesson*, *Student statistics*, *Lesson editor*), judul profil otomatis (`<username> - Sepuluh Jari 5.5`), menu pengaturan (`≡`), serta Minimize / Maximize / Close.
- **Toolbar Kursus & Pelajaran Cascading 2-Level**
  - Dropdown kursus lengkap: `EN 1. Introduction`, `EN 2. Beginner`, `EN 3. Experienced`, `EN 4. Advanced`, `EN 5. Testing`, `ID 1. Pengenalan`, `ID 2. Lancar & Mahir`, plus `Add more courses...`.
  - Submenu pelajaran 2 tingkat (*Section* -> *Lesson 1..9*) lengkap dengan tanda centang hijau (`✓`) untuk pelajaran yang telah selesai.
  - Indikator metrik toolbar adaptif per level (`WPM/CPM/KPM/Net WPM`, `Accuracy/Errors/Slowdown %`, dan `Remaining/Elapsed Time` hijau/merah).
- **3 Mode Tampilan Teks & 3 Perilaku Koreksi Kesalahan**
  - **One line, static cursor** (*Introduction* & *Beginner*): teks *Courier New Bold* bergulir ke kiri, kotak kursor berubah merah saat salah ketik, spasi salah ditandai titik tengah merah (`·`).
  - **One line, moving cursor** (*Experienced*): kursor bergerak sepanjang baris dan langsung mengarahkan jari kelingking kanan + animasi tangan ke tombol **`Back Space`** saat terjadi salah ketik.
  - **Multi-line text** (*Advanced* & *Testing*): paragraf multi-baris lengkap dengan simbol `→` (Tab) dan `↵` (Enter).
  - **Dual Progress Bar**: bar kuning batas waktu per karakter (*Slowdown*) + bar hijau progres pelajaran.
- **Keyboard Virtual Berwarna (Palet 8C01) + Numpad + Animasi Tangan Transparan**
  - Tombol beveled glossy 3D lengkap dengan kotak posisi dasar hitam (`A S D F`, `J K L ;`, `4 5 6 +`), 3 skema warna (*Five colours*, *Two colours*, *One colour*), dan sorotan tombol aktif gelap.
  - Poligon tangan transparan bergaris ganda (*putih + abu gelap*) yang seluruh tangannya meluncur halus ke pusat tombol target (termasuk `Shift` & `Back Space`) dengan sorotan jari aktif hijau.
  - Bilah petunjuk jari terpisah kiri/kanan (termasuk petunjuk simultan kiri + `Shift` kanan) serta pesan posisi dasar `Put your fingers in the base position: F J . Start by pressing any key`.
- **Hasil Pelajaran 3-Tab, Statistik Siswa, & Editor Pelajaran 3-Panel**
  - Layar hasil akhir (*Results*, *Detailed statistics*, *Errors overview*) dengan rumus asli RapidTyping (`Net WPM`, `Overall rating`, `Slowdown %`).
  - Grafik perkembangan WPM/Akurasi/Slowdown, *heatmap* akurasi per tombol, riwayat sesi, ekspor `.csv`, serta editor pelajaran 3-panel dengan impor `.txt`.

## Build & Jalankan

```bash
# Jalankan mode debug
cargo run

# Build executable release Windows (.exe)
cargo build --release
```

File executable hasil kompilasi berada di `target/release/sepuluh-jari.exe`.
