# Sepuluh Jari

Aplikasi desktop Windows untuk belajar mengetik 10 jari (*touch typing tutor*) yang terinspirasi dari **RapidTyping 5.5**, dibangun secara native menggunakan **Tauri v2 (Rust + React + TypeScript + Vite)**.

## Fitur Utama

- **Tampilan Klasik & Ramah Belajar**
  - Jendela desktop frameless dengan bilah judul gelap dan 3 tab utama (*Latihan Saat Ini*, *Statistik Siswa*, *Editor Pelajaran*).
  - Kanvas mengetik horizontal *monospace* dengan kotak kursor aktif, indikator progres bar di bagian bawah, dan 5 pilihan tema latar belakang (*Langit Cerah*, *Hutan Pagi*, *Lautan Tenang*, *Malam Berbintang*, *Minimalis Fokus*).
- **Keyboard Virtual Berwarna + Panduan Tangan Transparan**
  - Tata letak lengkap ANSI 104 tombol + **Numpad** di sisi kanan, lengkap dengan kode warna zona jari (kelingking, manis, tengah, telunjuk kiri/kanan, dan ibu jari).
  - Overlay sepasang tangan transparan yang secara dinamis menyorot jari aktif beserta jangkauan baris tombol dan tombol `Shift` berlawanan untuk huruf kapital/simbol.
  - Bilah petunjuk jari real-time + efek suara ketikan & tanda salah sintetis (Web Audio).
- **Kurikulum Lengkap (Indonesia, Inggris, & Numpad)**
  - `ID 1. Pengenalan`, `ID 2. Pemula`, `ID 3. Mahir`
  - `EN 1. Introduction`, `EN 2. Beginner`, `EN 3. Experienced`
  - `Numpad 10-Key`
- **Statistik Siswa & Peta Akurasi Tombol**
  - Pencatatan riwayat sesi otomatis per profil siswa (WPM, CPM, Akurasi %, Perlambatan, dan Penilaian Bintang).
  - Grafik perkembangan WPM/Akurasi serta *heatmap* akurasi per tombol.
- **Editor Pelajaran & Impor `.txt`**
  - Tambah kursus/pelajaran sendiri, edit teks latihan, atur target WPM & akurasi, atau impor file `.txt` langsung menjadi latihan baru.
- **Multi-Profil & Bilingual**
  - Mendukung banyak profil siswa tersimpan lokal secara otomatis di `%APPDATA%` dan pergantian bahasa antarmuka **Bahasa Indonesia / English**.

## Teknologi

- **Desktop Runtime**: Tauri v2 (Rust + WebView2)
- **Frontend**: React 19, TypeScript, Vite 6, Lucide Icons

## Cara Menjalankan & Build

```bash
# Install dependensi frontend
npm install

# Jalankan mode pengembangan desktop
npm run tauri dev

# Build aplikasi release Windows (.exe)
npm run tauri build -- --no-bundle
```

File executable hasil kompilasi berada di `src-tauri/target/release/sepuluh-jari.exe`.
