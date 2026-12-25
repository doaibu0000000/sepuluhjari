# Arsitektur & Design Patterns — Sepuluh Jari

**Sepuluh Jari** dibangun menggunakan **100% Pure Rust** dan **`egui` / `eframe`** dengan pendekatan **Clean Architecture (Layered Architecture)** serta kombinasi design patterns yang modular, mudah diuji, dan bebas ketergantungan runtime eksternal.

## Struktur Modul

```text
src/
├── main.rs                      # Entrypoint & native eframe bootstrapper
├── app/                         # Application Layer (MVU / Mediator Pattern)
│   ├── state.rs                 # Centralized AppState store
│   └── controller.rs            # Event loop, global shortcuts, action dispatcher
├── domain/                      # Core Business Domain (Zero UI logic)
│   ├── course.rs                # Entity: Course, Lesson, Level, ViewMode, ErrorBehavior
│   ├── keyboard.rs              # Strategy: ANSI 104 + Numpad layout & 8C01 finger zones
│   ├── metrics.rs               # Pure functions: Gross/Net WPM, CPM, KPM, Accuracy, Slowdown, Rating
│   ├── profile.rs               # Value objects: StudentProfile, AppSettings, PersistedState
│   └── typing_engine.rs         # Finite State Machine (FSM) untuk pengetikan & Backspace universal
├── data/                        # Curriculum Repository & Localization
│   ├── courses_en.rs            # EN 1. Introduction s.d. EN 5. Testing
│   ├── courses_id.rs            # ID 1. Pengenalan & ID 2. Lancar & Mahir
│   └── i18n.rs                  # Helper translasi dwibahasa EN / ID
├── infra/                       # Infrastructure Adapters (Hexagonal Ports/Adapters)
│   ├── audio.rs                 # Win32 winmm PCM WAV synthesizer adapter (live volume scaling)
│   ├── fonts.rs                 # Native Windows system font loader (Courier New Bold & Segoe UI)
│   └── storage.rs               # Atomic JSON persistence repository & CSV exporter
├── presentation/                # Presentation Layer (Component + Shell Pattern)
│   ├── theme.rs                 # Exact RapidTyping color tokens, shadows, beveled shaders
│   ├── components/              # Komponen visual granular (Titlebar, Toolbar, Canvas, HintBar, Keyboard, Hands)
│   ├── views/                   # Halaman penuh (StatisticsView, EditorView)
│   └── dialogs/                 # Dialog berbingkai konsisten berbasis `chrome.rs` (Template Method)
└── bin/
    └── setup_installer.rs       # Self-extracting native Windows Setup Wizard (.exe)
```

## Design Patterns yang Diterapkan

1. **Clean / Layered Architecture**: Pemisahan tegas antara `domain` (aturan mengetik, rumus WPM/Akurasi, struktur papan ketik), `infra` (audio Win32, filesystem JSON, font Windows), `app` (orkestrasi state & input), dan `presentation` (rendering `egui`).
2. **Finite State Machine (FSM)** di `domain/typing_engine.rs`: Mengelola transisi karakter (`Pending -> Correct / Error / Delayed`), status `awaiting_backspace`, timer per karakter (*Slowdown*), serta koreksi `Back Space` lintas semua mode kursus secara deterministik.
3. **MVU / Mediator Pattern** di `app/controller.rs`: Seluruh aksi dari komponen UI (`TitleBarAction`, `ToolbarAction`, `EditorAction`, `ResultAction`, `StatsAction`) dikembalikan sebagai *typed command enums* dan diproses secara terpusat di satu titik.
4. **Template Method / Shell Pattern** di `presentation/dialogs/chrome.rs`: Menyediakan bingkai dialog gelap `35px` + frame `7px` + footer `45px` yang seragam untuk seluruh dialog (*Options*, *Results*, *Add more courses*, *Student Login*, *About*).
5. **Adapter & Repository Pattern** di `infra/`: Menyembunyikan detail OS Windows (`winmm.dll`, `%APPDATA%` atomic write, `C:\Windows\Fonts`) di balik antarmuka Rust yang aman dan bersih.
