use crate::model::{Course, CourseLevel, ErrorBehavior, Lesson, LessonViewMode};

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

pub fn builtin_courses() -> Vec<Course> {
    vec![
        // ============================================================
        // EN 1. Introduction (Exact RapidTyping 5.5 4-section structure!)
        // ============================================================
        Course {
            id: "en-1-intro".into(),
            name: "EN 1. Introduction".into(),
            description: "First time using keyboard. Covers home row, top row, bottom row, Shift keys, digit keys, and numeric pad.".into(),
            level: CourseLevel::Introduction,
            view_mode: LessonViewMode::OneLineStaticCursor,
            error_behavior: ErrorBehavior::TypeRightChar,
            goal_wpm: 15,
            max_error_pct: 5.0,
            max_slowdown_pct: 10.0,
            show_speed_in_toolbar: false,
            show_accuracy_in_toolbar: false,
            base_position_hint: true,
            duration_limit_sec: 45,
            is_custom: false,
            lessons: vec![
                // 1. Basics (Lessons 1..9)
                lesson("en1-b1", "1. Basics", "Lesson 1", "f j d k f j d k f j d k f j d k f d j k d f k j f j d k f j d k", false),
                lesson("en1-b2", "1. Basics", "Lesson 2", "s l a ; s l a ; s l a ; s l a ; a s l ; s a ; l s l a ; d k f j", false),
                lesson("en1-b3", "1. Basics", "Lesson 3", "g h t y g h t y g h t y g h t y f g j h t y g h d f g h j k t y", false),
                lesson("en1-b4", "1. Basics", "Lesson 4", "v m b n v m b n v m b n v m b n f v j m f b j n v m b n f j d k", false),
                lesson("en1-b5", "1. Basics", "Lesson 5", "r u e i r u e i r u e i r u e i f r j u d e k i r u e i f j d k", false),
                lesson("en1-b6", "1. Basics", "Lesson 6", "w o q p w o q p w o q p w o q p s w l o a q ; p w o q p r u e i", false),
                lesson("en1-b7", "1. Basics", "Lesson 7", "c , x . c , x . c , x . c , x . d c k , s x l . c , x . v m b n", false),
                lesson("en1-b8", "1. Basics", "Lesson 8", "z / ' \\ z / ' \\ z / ' \\ z / ' \\ a z ; / ' \\ a z s l d k f j", false),
                lesson("en1-b9", "1. Basics", "Lesson 9", "` [ - ] = ` [ - ] = ` [ - ] = ` [ - ] = ; ' [ ] - = ` [ ] - =", false),
                // 2. Shift keys (Lessons 1..9)
                lesson("en1-s1", "2. Shift keys", "Lesson 1", "F J D K F J D K f F j J d D k K F J D K F D J K f j d k F J D K", false),
                lesson("en1-s2", "2. Shift keys", "Lesson 2", "S L A : S L A : s S l L a A ; : S L A : A S L : s l a ; S L A :", false),
                lesson("en1-s3", "2. Shift keys", "Lesson 3", "G H T Y G H T Y g G h H t T y Y G H T Y F G J H g h t y G H T Y", false),
                lesson("en1-s4", "2. Shift keys", "Lesson 4", "V M B N V M B N v V m M b B n N V M B N F V J M v m b n V M B N", false),
                lesson("en1-s5", "2. Shift keys", "Lesson 5", "R U E I R U E I r R u U e E i I R U E I F R J U r u e i R U E I", false),
                lesson("en1-s6", "2. Shift keys", "Lesson 6", "W O Q P W O Q P w W o O q Q p P W O Q P S W L O w o q p W O Q P", false),
                lesson("en1-s7", "2. Shift keys", "Lesson 7", "C < X > C < X > c C , < x X . > C < X > D C K < c , x . C < X >", false),
                lesson("en1-s8", "2. Shift keys", "Lesson 8", "Z ? \" | Z ? \" | z Z / ? ' \" \\ | Z ? \" | A Z ; ? z / ' \\ Z ? \" |", false),
                lesson("en1-s9", "2. Shift keys", "Lesson 9", "~ { _ } + ~ { _ } + ` ~ [ { - _ ] } = + ~ { _ } + [ ] { } - _ = +", false),
                // 3. Digit keys (Lessons 1..3)
                lesson("en1-d1", "3. Digit keys", "Lesson 1", "4 7 3 8 4 7 3 8 4 5 6 7 3 4 7 8 4 7 3 8 5 6 4 7 3 8 4 7 3 8", false),
                lesson("en1-d2", "3. Digit keys", "Lesson 2", "2 9 1 0 2 9 1 0 1 2 3 4 7 8 9 0 2 9 1 0 1 0 2 9 5 6 3 8 4 7", false),
                lesson("en1-d3", "3. Digit keys", "Lesson 3", "! @ # $ % ^ & * ( ) ! 1 @ 2 # 3 $ 4 % 5 ^ 6 & 7 * 8 ( 9 ) 0", false),
                // 4. Numeric pad (Lessons 1..2)
                lesson("en1-n1", "4. Numeric pad", "Lesson 1", "4 5 6 4 5 6 7 8 9 7 8 9 1 2 3 1 2 3 0 4 5 6 7 8 9 1 2 3 0", true),
                lesson("en1-n2", "4. Numeric pad", "Lesson 2", "4 + 5 - 6 * 7 / 8 . 9 + 0 1 2 3 4 5 6 7 8 9 + - * / . 0", true),
            ],
        },

        // ============================================================
        // EN 2. Beginner (Exact RapidTyping 5.5 ffjj ffjj progression!)
        // ============================================================
        Course {
            id: "en-2-beginner".into(),
            name: "EN 2. Beginner".into(),
            description: "Helps you learn key positions so you know which finger strikes every key without looking at the keyboard.".into(),
            level: CourseLevel::Beginner,
            view_mode: LessonViewMode::OneLineStaticCursor,
            error_behavior: ErrorBehavior::TypeRightChar,
            goal_wpm: 25,
            max_error_pct: 4.0,
            max_slowdown_pct: 8.0,
            show_speed_in_toolbar: true,
            show_accuracy_in_toolbar: true,
            base_position_hint: true,
            duration_limit_sec: 90,
            is_custom: false,
            lessons: vec![
                lesson("en2-b1", "1. Basics", "Lesson 1", "ffjj ffjj ffjj jjff jjff jjff ddff ddff ddff jjkk jjkk jjkk ffkk ffkk ffkk jjdd jjdd jjdd ffdd ffdd ffdd kkjj kkjj kkjj ddkk ddkk ddkk kkdd kkdd kkdd", false),
                lesson("en2-b2", "1. Basics", "Lesson 2", "ssll ssll ssll llss llss llss aass aass aass ll;; ll;; ll;; ss;; ss;; ss;; llaa llaa llaa ssaa ssaa ssaa ;;ll ;;ll ;;ll aa;; aa;; aa;; ;;aa ;;aa ;;aa", false),
                lesson("en2-b3", "1. Basics", "Lesson 3", "gghh gghh gghh hhgg hhgg hhgg ffgg ffgg ffgg jjhh jjhh jjhh ttgg ttgg ttgg yyhh yyhh yyhh ttyy ttyy ttyy yytt yytt yytt fghj fghj fghj ghty ghty ghty", false),
                lesson("en2-b4", "1. Basics", "Lesson 4", "vvmm vvmm vvmm mmvv mmvv mmvv bbnn bbnn bbnn nnbb nnbb nnbb fvvf fvvf jmmj jmmj fbbf fbbf jnnj jnnj vmbn vmbn vmbn bnmv bnmv bnmv", false),
                lesson("en2-b5", "1. Basics", "Lesson 5", "rruu rruu rruu uurr uurr uurr eeii eeii eeii iiee iiee iiee frrf frrf juuj juuj deed deed kiik kiik ruei ruei ruei eiru eiru eiru", false),
                lesson("en2-b6", "1. Basics", "Lesson 6", "wwoo wwoo wwoo ooww ooww ooww qqpp qqpp qqpp ppqq ppqq ppqq swws swws lool lool aqqa aqqa ;pp; ;pp; woqp woqp woqp qpow qpow qpow", false),
                lesson("en2-b7", "1. Basics", "Lesson 7", "cc,, cc,, cc,, ,,cc ,,cc ,,cc xx.. xx.. xx.. ..xx ..xx ..xx dccd dccd k,,k k,,k sxxs sxxs l..l l..l cx,. cx,. cx,. ,.cx ,.cx ,.cx", false),
                lesson("en2-b8", "1. Basics", "Lesson 8", "zz// zz// zz// //zz //zz //zz ''\\\\ ''\\\\ ''\\\\ azza azza ;//; ;//; z/'\\ z/'\\ z/'\\ ask; glad fall hall dash flash salad flask", false),
                lesson("en2-b9", "1. Basics", "Lesson 9", "[[-- ]]-- ==[[ ``]] --== [[]] ``-- ==;; ''[[ ]]-- ==`` the quick brown fox jumps over the lazy dog", false),
                lesson("en2-s1", "2. Shift keys", "Lesson 1", "FfJj FfJj JjFf JjFf DdKk DdKk KkDd KkDd FdJk FdJk DfKj DfKj Glad Flag Fall Hall Dash Flash Salad", false),
                lesson("en2-s2", "2. Shift keys", "Lesson 2", "SsLl SsLl Aa:: Aa:: Sad Lad Dad Ask All Lass Glass Flask Alaska Dallas Kansas", false),
                lesson("en2-s3", "2. Shift keys", "Lesson 3", "GgHh GgHh TtYy TtYy Great Height Today Youth That They This Then There", false),
                lesson("en2-s4", "2. Shift keys", "Lesson 4", "QqWw EeRr UuIi OoPp Quiet Water Earth River Under Island Ocean Power", false),
                lesson("en2-d1", "3. Digit keys", "Lesson 1", "4477 7744 3388 8833 5566 6655 4567 7654 3456 6543 3847 4738 2026 1998", false),
                lesson("en2-d2", "3. Digit keys", "Lesson 2", "1100 0011 2299 9922 1234 5678 9012 1029 3847 5601 2025 2026 1708 1945", false),
                lesson("en2-n1", "4. Numeric pad", "Lesson 1", "4455 5566 6644 456 654 546 465 564 645 4564 5645 6456 4456 5564 6645", true),
                lesson("en2-n2", "4. Numeric pad", "Lesson 2", "7788 8899 9977 789 987 748 859 967 478 589 697 7894 8975 9786 7890", true),
                lesson("en2-n3", "4. Numeric pad", "Lesson 3", "1122 2233 3300 123 321 102 203 301 147 258 369 100 250 375 905 1230", true),
            ],
        },

        // ============================================================
        // EN 3. Experienced (Moving cursor + Back Space error correction!)
        // ============================================================
        Course {
            id: "en-3-experienced".into(),
            name: "EN 3. Experienced".into(),
            description: "Improves your typing speed by memorizing frequently used syllables and words with Back Space correction.".into(),
            level: CourseLevel::Experienced,
            view_mode: LessonViewMode::OneLineMovingCursor,
            error_behavior: ErrorBehavior::CorrectWithBksp,
            goal_wpm: 40,
            max_error_pct: 3.0,
            max_slowdown_pct: 6.0,
            show_speed_in_toolbar: true,
            show_accuracy_in_toolbar: true,
            base_position_hint: true,
            duration_limit_sec: 120,
            is_custom: false,
            lessons: vec![
                lesson("en3-p1-a", "Part 1", "a", "aba aba aba act act act ado ado ado afa afa afa ala ala ala ali ali ali alo alo alo alw alw alw ama ama ama amb amb amb ank ank ank aro aro aro ash ash ash aut aut aut ave ave ave", false),
                lesson("en3-p1-b", "Part 1", "b", "bab bab bab bac bac bac bad bad bad bag bag bag bai bai bai ban ban ban bar bar bar ben ben ben bed bed bed bef bef bef bel bel bel big big big bik bik bik bil bil bil bob bob bob bor bor bor bra bra bra", false),
                lesson("en3-p1-c", "Part 1", "c", "cab cab cab caf caf caf cak cak cak cen cen cen cer cer cer cha cha cha che che che cir cir cir cla cla cla cli cli cli clo clo clo clu clu clu coc coc coc cod cod cod cof cof cof coo coo coo cop cop cop", false),
                lesson("en3-p1-d", "Part 1", "d", "dad dad dad dan dan dan das das das daf daf daf dat dat dat daw daw daw day day day dea dea dea deb deb deb dec dec dec dee dee dee def def def del del del dis dis dis dev dev dev dra dra dra dru dru dru", false),
                lesson("en3-p1-e", "Part 1", "e", "eac eac eac eag eag eag ear ear ear eat eat eat eas eas eas ech ech ech edi edi edi eff eff eff equ equ equ eig eig eig ela ela ela eld eld eld ele ele ele eme eme eme enl enl enl epi epi epi eve eve eve", false),
                lesson("en3-p1-f", "Part 1", "f", "fab fab fab fac fac fac fad fad fad fai fai fai fal fal fal fem fem fem fee fee fee fel fel fel fen fen fen fet fet fet fid fid fid fie fie fie fif fif fif fin fin fin fiv fiv fiv fla fla fla fli fli fli", false),
                lesson("en3-p2-a", "Part 2", "A a", "act act act action Alice, add add add address Adam, age age age agent Agnes, air air air airplane Alan, all all all alloy Albert, and and and android Andrew, art art art artist Arthur.", false),
                lesson("en3-p2-b", "Part 2", "B b", "bad bad bad badge Baker, bag bag bag baggage Bali, ban ban ban banner Bandung, bar bar bar barrel Barbara, bed bed bed bedroom Benjamin, big big big bright Borneo, box box box boxer Brian.", false),
                lesson("en3-p2-c", "Part 2", "C c", "cab cab cab cabin Cairo, cal cal cal calendar Calvin, cam cam cam camera Camila, can can can candle Canada, car car car carpet Carlos, cat cat cat castle Catherine, cle cle cle clear Clara.", false),
            ],
        },

        // ============================================================
        // EN 4. Advanced (Multi-line paragraph text with Tab → & Enter ↵!)
        // ============================================================
        Course {
            id: "en-4-advanced".into(),
            name: "EN 4. Advanced".into(),
            description: "Perfect your touch typing fluency by typing real multi-paragraph formatted texts with tabs and line breaks.".into(),
            level: CourseLevel::Advanced,
            view_mode: LessonViewMode::MultiLineText,
            error_behavior: ErrorBehavior::CorrectWithBksp,
            goal_wpm: 50,
            max_error_pct: 2.5,
            max_slowdown_pct: 5.0,
            show_speed_in_toolbar: true,
            show_accuracy_in_toolbar: true,
            base_position_hint: false,
            duration_limit_sec: 300,
            is_custom: false,
            lessons: vec![
                lesson(
                    "en4-l1",
                    "",
                    "Lesson 1",
                    "\tCall your family at least once a week and let them know you care. You do not need a special occasion for this. They will be very happy to hear your voice.\n\n\tTake a quiet moment each morning to sit calmly and appreciate the peacefulness around you. A calm mind helps every finger move with natural rhythm and grace.\n\n\tFeed the birds at your local park or water a small plant on your desk. Small acts of kindness every day create lasting warmth in the world.",
                    false,
                ),
                lesson(
                    "en4-l2",
                    "",
                    "Lesson 2",
                    "\tGood posture is the quiet secret of effortless typing speed. Keep your back upright, relax your shoulders, and let your wrists hover gently above the desk.\n\n\tKeep your eyes focused on the text ahead rather than on your fingertips. Whenever you make a mistake, pause calmly, press Back Space, and restore your rhythm.\n\n\tWith fifteen minutes of steady daily practice, accuracy becomes automatic and speed grows naturally.",
                    false,
                ),
                lesson(
                    "en4-l3",
                    "",
                    "Lesson 3",
                    "\tModern software engineers write thousands of lines of code every month. Mastering symbols such as (), [], {}, ->, ::, and && turns ideas into working programs smoothly.\n\n\tfn compute_wpm(chars: usize, secs: f32) -> f32 {\n\t\t(chars as f32 / 5.0) / (secs / 60.0)\n\t}",
                    false,
                ),
            ],
        },

        // ============================================================
        // EN 5. Testing (Multi-line speed & accuracy test!)
        // ============================================================
        Course {
            id: "en-5-testing".into(),
            name: "EN 5. Testing".into(),
            description: "Tests your overall touch typing speed, net WPM, accuracy, and consistency on realistic passages.".into(),
            level: CourseLevel::Testing,
            view_mode: LessonViewMode::MultiLineText,
            error_behavior: ErrorBehavior::ContinueOnError,
            goal_wpm: 55,
            max_error_pct: 2.0,
            max_slowdown_pct: 5.0,
            show_speed_in_toolbar: true,
            show_accuracy_in_toolbar: true,
            base_position_hint: false,
            duration_limit_sec: 180,
            is_custom: false,
            lessons: vec![
                lesson(
                    "en5-t1",
                    "",
                    "Test 1",
                    "Test 1\n\n\tThe morning breeze drifted across the quiet meadow as sunlight warmed the tall grass. Distant hills faded from emerald green into pale sky blue, and a narrow winding trail led down toward the river bend.\n\n\tNear the wooden bridge, two travelers paused to check their compass and folded paper map. They still had twelve miles to cover before dusk, yet neither of them felt rushed; steady steps always outlast frantic sprints.",
                    false,
                ),
                lesson(
                    "en5-t2",
                    "",
                    "Test 2",
                    "Test 2\n\n\tPrecision in touch typing comes from muscle memory built through clean repetitions. Every time your fingers return to the home row keys A S D F and J K L ;, your hands re-anchor their spatial map of the entire board.\n\n\tMeasure progress by net speed rather than raw bursts. High accuracy eliminates costly backspaces and produces smooth, dependable output across every document you write.",
                    false,
                ),
                lesson(
                    "en5-t3",
                    "",
                    "Test 3",
                    "Test 3\n\n\tAcross the Indonesian archipelago, more than seventeen thousand islands stretch along the equator from Sabang to Merauke. Rich forests, volcanic peaks, coral reefs, and vibrant local traditions weave together into a remarkable tapestry of culture and nature.",
                    false,
                ),
            ],
        },

        // ============================================================
        // ID 1. Pengenalan (Kursus Bahasa Indonesia!)
        // ============================================================
        Course {
            id: "id-1-pengenalan".into(),
            name: "ID 1. Pengenalan".into(),
            description: "Latihan dasar sepuluh jari Bahasa Indonesia dari baris tengah, baris atas, baris bawah, Shift, hingga Numpad.".into(),
            level: CourseLevel::Introduction,
            view_mode: LessonViewMode::OneLineStaticCursor,
            error_behavior: ErrorBehavior::TypeRightChar,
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

        // ============================================================
        // ID 2. Pemula & Mahir (Kalimat & Paragraf Nusantara)
        // ============================================================
        Course {
            id: "id-2-mahir".into(),
            name: "ID 2. Lancar & Mahir".into(),
            description: "Melatih kecepatan dan ketepatan mengetik kalimat harian, tanda baca, serta paragraf panjang Bahasa Indonesia.".into(),
            level: CourseLevel::Advanced,
            view_mode: LessonViewMode::MultiLineText,
            error_behavior: ErrorBehavior::CorrectWithBksp,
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
