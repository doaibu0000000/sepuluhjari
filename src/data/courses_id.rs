use crate::domain::course::{Course, CourseLevel, ErrorBehavior, Lesson, LessonViewMode};

fn lesson(id: &str, section: &str, name: &str, text: &str, is_numpad: bool) -> Lesson {
    Lesson {
        id: id.to_string(),
        section: section.to_string(),
        name: name.to_string(),
        text: text.to_string(),
        is_numpad,
        is_custom: false,
    }
}

/// Optional Bahasa Indonesia curriculum toggleable via "Add more courses..."!
pub fn indonesian_courses() -> Vec<Course> {
    vec![
        Course {
            id: "id-1-pengenalan".into(),
            name: "ID 1. Pengenalan".into(),
            description: "Latihan dasar sepuluh jari Bahasa Indonesia mulai dari baris tengah hingga Numpad.".into(),
            language_group: "id".into(),
            level: CourseLevel::Introduction,
            view_mode: LessonViewMode::OneLineStaticCursor,
            error_behavior: ErrorBehavior::TypeRightChar,
            disable_backspace: false,
            goal_wpm: 20,
            max_error_pct: 5.0,
            max_slowdown_pct: 10.0,
            show_speed_in_toolbar: false,
            show_accuracy_in_toolbar: false,
            base_position_hint: true,
            duration_limit_sec: 45,
            is_custom: false,
            lessons: vec![
                lesson("id1-1", "1. Dasar", "Pelajaran 1 (f j d k)", "f j d k f j d k f j d k f j d k f d j k d f k j f j d k f j d k", false),
                lesson("id1-2", "1. Dasar", "Pelajaran 2 (s l a ;)", "s l a ; s l a ; a s d f j k l ; f d s a j k l ; s l a ; d k f j", false),
                lesson("id1-3", "1. Dasar", "Pelajaran 3 (g h)", "f g j h g h f j d g k h s g l h a g ; h ada saja gala jala kaca lada", false),
                lesson("id1-4", "2. Baris Atas", "Pelajaran 4 (e i r u t y)", "f r j u d e k i f t j y hari jari dari tari kayu ratu satu kita gitar", false),
                lesson("id1-5", "2. Baris Atas", "Pelajaran 5 (q w o p)", "a q s w l o ; p kopi roti topi pagi sore pohon pulau warung warna", false),
                lesson("id1-6", "3. Baris Bawah", "Pelajaran 6 (z x c v b n m)", "f v j m f b j n d c k , s x l . a z baca nama cinta bunga bulan malam", false),
                lesson("id1-7", "4. Huruf Kapital", "Pelajaran 7 (Shift)", "Jakarta Bandung Surabaya Medan Bali Yogyakarta Semarang Makassar Sepuluh Jari", false),
                lesson("id1-8", "5. Numpad", "Pelajaran 8 (Numpad)", "4 5 6 4 5 6 7 8 9 7 8 9 1 2 3 0 4 5 6 7 8 9 1 2 3 0", true),
            ],
        },
        Course {
            id: "id-2-mahir".into(),
            name: "ID 2. Lancar & Mahir".into(),
            description: "Melatih kecepatan dan ketepatan mengetik kalimat dan paragraf Bahasa Indonesia.".into(),
            language_group: "id".into(),
            level: CourseLevel::Advanced,
            view_mode: LessonViewMode::MultiLineText,
            error_behavior: ErrorBehavior::ContinueOnError,
            disable_backspace: false,
            goal_wpm: 45,
            max_error_pct: 3.0,
            max_slowdown_pct: 6.0,
            show_speed_in_toolbar: true,
            show_accuracy_in_toolbar: true,
            base_position_hint: false,
            duration_limit_sec: 180,
            is_custom: false,
            lessons: vec![
                lesson(
                    "id2-1",
                    "Kalimat",
                    "Pelajaran 1 - Kebiasaan Baik",
                    "\tMengetik sepuluh jari tanpa melihat papan ketik melatih memori otot setiap jari agar pikiran mengalir lancar menjadi tulisan.\n\n\tBerlatih lima belas menit setiap hari dengan fokus pada akurasi jauh lebih efektif daripada mengetik tergesa-gesa tetapi sering salah.",
                    false,
                ),
                lesson(
                    "id2-2",
                    "Paragraf",
                    "Pelajaran 2 - Keindahan Nusantara",
                    "\tIndonesia adalah negara kepulauan terbesar di dunia yang membentang indah dari Sabang sampai Merauke. Ragam bahasa daerah, kuliner tradisional, musik, dan keramahan masyarakatnya menjadi kekayaan budaya yang patut kita jaga bersama.\n\n\tSetiap langkah kecil yang dilakukan dengan tekun akan membawa hasil yang besar di masa depan.",
                    false,
                ),
            ],
        },
    ]
}
