<div align="center">

<img src="assets/docs/logo.png" alt="Sepuluh Jari Logo" width="128" height="128" />

# Sepuluh Jari

**Aplikasi Desktop Native Belajar Mengetik 10 Jari (*Touch Typing Tutor*) — 100% Pure Rust + `egui`**

[![Release](https://img.shields.io/github/v/release/doaibu0000000/sepuluhjari?style=for-the-badge&color=2351F5&logo=github)](https://github.com/doaibu0000000/sepuluhjari/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-100%25%20Pure-000000?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![egui](https://img.shields.io/badge/UI-egui%20%2F%20eframe%200.38-1D4ED8?style=for-the-badge)](https://github.com/emilk/egui)
[![Platform](https://img.shields.io/badge/Windows-x64%20Native-0078D6?style=for-the-badge&logo=windows)](https://github.com/doaibu0000000/sepuluhjari/releases/latest)
[![License](https://img.shields.io/badge/License-MIT-22C55E?style=for-the-badge)](LICENSE)

<br />

[**⬇ Unduh Installer Windows (.exe)**](https://github.com/doaibu0000000/sepuluhjari/releases/latest) &nbsp;•&nbsp;
[**📦 Versi Portable (.zip)**](https://github.com/doaibu0000000/sepuluhjari/releases/latest) &nbsp;•&nbsp;
[**📐 Arsitektur & Design Patterns**](docs/ARCHITECTURE.md)

<br />

<img src="assets/docs/screenshot_main.png" alt="Sepuluh Jari Live Desktop Screenshot" width="900" />

</div>

---

## Ringkasan

**Sepuluh Jari** adalah aplikasi desktop Windows native berkecepatan tinggi yang dirancang untuk melatih keterampilan mengetik sepuluh jari (*touch typing*) secara akurat, terstruktur, dan nyaman. Dibangun **100% dengan Pure Rust** dan rendering GPU **`egui` / `eframe` (OpenGL)** tanpa Node.js, Electron, maupun WebView2 — menghasilkan satu file executable ringan yang langsung berjalan instan dengan konsumsi memori minimal.

---

## Instalasi Cepat (Windows x64)

Buka halaman [**GitHub Releases**](https://github.com/doaibu0000000/sepuluhjari/releases/latest) dan pilih salah satu paket:

| Paket | File | Keterangan |
| :--- | :--- | :--- |
| **Windows Setup Wizard** *(Direkomendasikan)* | `SepuluhJari-Setup-v1.0.0-win64.exe` | Installer GUI otomatis — memasang ke `%LOCALAPPDATA%\Programs\Sepuluh Jari`, membuat shortcut **Start Menu** & **Desktop**, serta mendaftarkan **Uninstall** di *Windows Settings → Apps*. |
| **Portable Edition** | `SepuluhJari-Portable-v1.0.0-win64.zip` | Ekstrak lalu jalankan langsung `Sepuluh Jari.exe` tanpa instalasi. |
| **Checksum Verifikasi** | `SHA256SUMS.txt` | Hash SHA-256 resmi untuk verifikasi integritas file rilis. |

---

## Fitur Utama

### 1. Mesin Mengetik Presisi & Koreksi `Back Space` Universal
- **3 Mode Tampilan Pelajaran**:
  - *One line, static cursor* (`EN 1. Introduction`, `EN 2. Beginner`) — teks *Courier New Bold* bergulir mulus ke kiri dengan kotak kursor aktif.
  - *One line, moving cursor* (`EN 3. Experienced`) — kursor bergerak sepanjang baris dan langsung mengarahkan tangan kanan ke tombol **`Back Space`** saat salah ketik.
  - *Multi-line text* (`EN 4. Advanced`, `EN 5. Testing`) — teks multi-paragraf lengkap dengan simbol Tab (`→`) dan Enter (`↵`).
- **Koreksi `Back Space` Lintas Semua Kursus** — mendukung penghapusan kesalahan atau mundur karakter di seluruh tingkat kursus.
- **Penanda Visual Kesalahan & Perlambatan** — huruf benar hijau (`#26B200`), salah merah (`#FF2323`), kesalahan spasi ditandai titik tengah merah (`·`), serta **Dual Progress Bar** (bar kuning batas waktu per karakter + bar hijau progres pelajaran).

### 2. Keyboard Virtual 8C01 + Numpad & Panduan Tangan Presisi
- **Tata Letak Lengkap ANSI 104 Tombol + Numpad** dengan proporsi tombol persegi `18×18`, tombol beveled 3D glossy, kotak posisi dasar hitam (`A S D F`, `J K L ;`, `4 5 6 +`), dan 3 skema warna (*Five colours*, *Two colours*, *One colour*).
- **Panduan Tangan Kontur Ganda Presisi** menggunakan kontur poligonal 46-titik bergaris ganda (*bayangan `#666666` + inti putih `#FFFFFF` + sorotan jari aktif hijau `#26B200` tanpa isi buram*) dengan skala seragam 1:1 dan penjangkaran presisi ke titik target setiap tombol (termasuk `Shift` & `Back Space`).
- **Bilah Petunjuk Jari Kiri/Kanan** menampilkan pesan posisi dasar sebelum mulai, petunjuk sisi kiri/kanan terpisah, petunjuk simultan `Shift` berlawanan, dan popup **Volume Speaker** vertikal.

### 3. Kurikulum Terstruktur, Statistik Siswa & Editor Pelajaran
- **Kurikulum Bawaan Lengkap**: `EN 1. Introduction` (4 seksi, 23 pelajaran), `EN 2. Beginner` (18 pelajaran), `EN 3. Experienced` (suku kata & kata), `EN 4. Advanced` (paragraf), `EN 5. Testing`, plus paket **Bahasa Indonesia** (`ID 1. Pengenalan`, `ID 2. Lancar & Mahir`) melalui dialog `Add more courses...`.
- **Layar Hasil 3 Tab** (*Results*, *Detailed statistics*, *Errors overview*) dengan perhitungan Gross/Net WPM, CPM, KPM, Accuracy %, Slowdown %, dan *Overall Rating*.
- **Statistik Siswa & Ekspor CSV**: Grafik perkembangan WPM/Accuracy/Slowdown, *heatmap* akurasi per tombol, riwayat multi-profil siswa tersimpan lokal secara atomik di `%APPDATA%\SepuluhJari`.
- **Editor Pelajaran 3 Panel**: Kelola kursus/pelajaran kustom, analisis frekuensi karakter, serta impor file `.txt` langsung via dialog file native Windows.
- **Audio Sintetis Native Win32**: Efek suara ketikan, spasi, kesalahan, perlambatan, dan hasil menggunakan sintesis PCM WAV in-memory via `winmm.dll` dengan kontrol volume real-time.

---

## Pintasan Keyboard

| Pintasan | Fungsi |
| :--- | :--- |
| `Ctrl + 1` / `2` / `3` | Pindah tab (*Current Lesson* / *Student Statistics* / *Lesson Editor*) |
| `F5` / `Esc` | Mulai atau jeda pelajaran |
| `F6` / `F7` | Pelajaran sebelumnya / berikutnya |
| `F8` / `Ctrl + R` | Ulangi pelajaran saat ini |
| `F9` / `Ctrl + K` | Tampilkan / sembunyikan keyboard virtual |
| `Ctrl + O` | Buka jendela *Options* |
| `Ctrl + L` | Ganti / kelola profil siswa |
| `F11` | Maximize / Restore jendela |
| `F1` | Tentang Sepuluh Jari |
| `Back Space` | Hapus kesalahan / mundur karakter |

---

## Arsitektur & Design Patterns

Kode sumber disusun mengikuti **Clean Architecture (Layered Architecture)** dengan pemisahan ketat antara domain bisnis, infrastruktur OS, koordinator MVU, dan lapisan presentasi `egui` (lihat detail lengkap di [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)):

```text
SepuluhJari/
├── .github/workflows/release.yml       # CI/CD otomatis build & publish GitHub Release Windows
├── assets/
│   ├── icons/                          # Ikon aplikasi multi-resolusi (.ico & .png)
│   └── docs/                           # Logo & tangkapan layar dokumentasi
├── docs/ARCHITECTURE.md                # Dokumentasi Clean Architecture & Design Patterns
├── src/
│   ├── main.rs                         # Bootstrapper eframe/egui & loader ikon
│   ├── app/                            # MVU Store & Mediator Controller (state, controller)
│   ├── domain/                         # Pure Domain Logic & FSM (course, keyboard, metrics, profile, typing_engine)
│   ├── data/                           # Curriculum Repository (courses_en, courses_id, i18n)
│   ├── infra/                          # OS Adapters (Win32 audio, system fonts, atomic JSON/CSV storage)
│   ├── presentation/                   # UI Layer (theme, components/, views/, dialogs/ dengan Dialog Chrome)
│   └── bin/setup_installer.rs          # Native Pure Rust Windows Setup Wizard (.exe)
├── build.rs                            # Embedding ikon Windows resource (.ico)
├── Cargo.toml
└── LICENSE
```

---

## Build dari Source Code

### Prasyarat
- **Rust Toolchain** (stable `>= 1.95`, edition 2024)
- Windows 10 / 11 (x64)

### Kompilasi Aplikasi & Installer

```powershell
# 1. Jalankan mode pengembangan
cargo run --bin sepuluh-jari

# 2. Build executable release standalone
cargo build --release --bin sepuluh-jari

# 3. (Opsional) Build Windows Setup Wizard (.exe)
$in = [System.IO.File]::OpenRead("target\release\sepuluh-jari.exe")
$out = [System.IO.File]::Create("installer\sepuluh-jari.exe.gz")
$gz = New-Object System.IO.Compression.GzipStream($out, [System.IO.Compression.CompressionLevel]::Optimal)
$in.CopyTo($gz); $gz.Dispose(); $out.Dispose(); $in.Dispose()
cargo build --release --features installer --bin sepuluh-jari-setup
```

---

## Lisensi

Didistribusikan di bawah lisensi **MIT**. Lihat file [LICENSE](LICENSE) untuk detail selengkapnya.
