use egui::Color32;
use crate::model::{KeyboardColorScheme, LanguageCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub enum FingerZone {
    LeftLittle,  // 5L
    LeftRing,    // 4L
    LeftMiddle,  // 3L
    LeftIndex,   // 2L
    LeftThumb,   // 1L
    RightThumb,  // 1R
    RightIndex,  // 2R
    RightMiddle, // 3R
    RightRing,   // 4R
    RightLittle, // 5R
}

impl FingerZone {
    pub fn is_left(self) -> bool {
        matches!(
            self,
            Self::LeftLittle | Self::LeftRing | Self::LeftMiddle | Self::LeftIndex | Self::LeftThumb
        )
    }

    /// Maps FingerZone to finger index 0..5 inside Hands\Default\1-1.xml:
    /// 0 = little, 1 = ring, 2 = middle, 3 = index, 4 = thumb
    pub fn finger_idx(self) -> usize {
        match self {
            Self::LeftLittle | Self::RightLittle => 0,
            Self::LeftRing | Self::RightRing => 1,
            Self::LeftMiddle | Self::RightMiddle => 2,
            Self::LeftIndex | Self::RightIndex => 3,
            Self::LeftThumb | Self::RightThumb => 4,
        }
    }

    pub fn display_name(self, lang: LanguageCode) -> &'static str {
        match (self, lang) {
            (Self::LeftLittle, LanguageCode::En) => "left little finger",
            (Self::LeftRing, LanguageCode::En) => "left ring finger",
            (Self::LeftMiddle, LanguageCode::En) => "left middle finger",
            (Self::LeftIndex, LanguageCode::En) => "left index finger",
            (Self::LeftThumb, LanguageCode::En) => "left thumb",
            (Self::RightThumb, LanguageCode::En) => "right thumb",
            (Self::RightIndex, LanguageCode::En) => "right index finger",
            (Self::RightMiddle, LanguageCode::En) => "right middle finger",
            (Self::RightRing, LanguageCode::En) => "right ring finger",
            (Self::RightLittle, LanguageCode::En) => "right little finger",
            (Self::LeftLittle, LanguageCode::Id) => "jari kelingking kiri",
            (Self::LeftRing, LanguageCode::Id) => "jari manis kiri",
            (Self::LeftMiddle, LanguageCode::Id) => "jari tengah kiri",
            (Self::LeftIndex, LanguageCode::Id) => "jari telunjuk kiri",
            (Self::LeftThumb, LanguageCode::Id) => "ibu jari kiri",
            (Self::RightThumb, LanguageCode::Id) => "ibu jari kanan",
            (Self::RightIndex, LanguageCode::Id) => "jari telunjuk kanan",
            (Self::RightMiddle, LanguageCode::Id) => "jari tengah kanan",
            (Self::RightRing, LanguageCode::Id) => "jari manis kanan",
            (Self::RightLittle, LanguageCode::Id) => "jari kelingking kanan",
        }
    }

    /// Exact RapidTyping 5.5 8C01 Five-Colour + Two-Colour + One-Colour palettes
    /// (with bright beveled top color, mid surface, shaded bottom, and active dark surface)
    pub fn colors(self, scheme: KeyboardColorScheme) -> KeyPalette {
        match scheme {
            KeyboardColorScheme::FiveColours => match self {
                // 5L / 5R: 8C01 = C66900 -> beveled glossy warm orange matching RapidTyping screenshot
                Self::LeftLittle | Self::RightLittle => KeyPalette {
                    top: Color32::from_rgb(0xFA, 0xA8, 0x3E),
                    mid: Color32::from_rgb(0xEC, 0x8F, 0x24),
                    bot: Color32::from_rgb(0xD6, 0x73, 0x0E),
                    active: Color32::from_rgb(0x6D, 0x3D, 0x16),
                    badge: Color32::from_rgb(0xF0, 0x8C, 0x24),
                    text: Color32::from_rgb(0x1E, 0x1E, 0x1E),
                },
                // 4L / 4R: 8C01 = D9BA04 -> glossy sunny yellow
                Self::LeftRing | Self::RightRing => KeyPalette {
                    top: Color32::from_rgb(0xFC, 0xEC, 0x45),
                    mid: Color32::from_rgb(0xF2, 0xDC, 0x1E),
                    bot: Color32::from_rgb(0xD8, 0xBF, 0x08),
                    active: Color32::from_rgb(0x74, 0x67, 0x06),
                    badge: Color32::from_rgb(0xF0, 0xDB, 0x1E),
                    text: Color32::from_rgb(0x1E, 0x1E, 0x1E),
                },
                // 3L / 3R: 8C01 = 0070FF -> glossy bright sky blue
                Self::LeftMiddle | Self::RightMiddle => KeyPalette {
                    top: Color32::from_rgb(0x3F, 0xA8, 0xFF),
                    mid: Color32::from_rgb(0x1F, 0x8F, 0xFC),
                    bot: Color32::from_rgb(0x0B, 0x72, 0xE6),
                    active: Color32::from_rgb(0x16, 0x4C, 0x80),
                    badge: Color32::from_rgb(0x1F, 0x8F, 0xFC),
                    text: Color32::from_rgb(0x14, 0x14, 0x14),
                },
                // 2L: 8C01 = F4610F -> glossy tangerine orange
                Self::LeftIndex => KeyPalette {
                    top: Color32::from_rgb(0xFD, 0x99, 0x42),
                    mid: Color32::from_rgb(0xF4, 0x82, 0x28),
                    bot: Color32::from_rgb(0xDF, 0x64, 0x12),
                    active: Color32::from_rgb(0x73, 0x43, 0x1D),
                    badge: Color32::from_rgb(0xF4, 0x82, 0x28),
                    text: Color32::from_rgb(0x1E, 0x1E, 0x1E),
                },
                // 2R: 8C01 = 5CB435 -> glossy lime green
                Self::RightIndex => KeyPalette {
                    top: Color32::from_rgb(0x94, 0xE4, 0x62),
                    mid: Color32::from_rgb(0x77, 0xD2, 0x47),
                    bot: Color32::from_rgb(0x57, 0xB2, 0x2C),
                    active: Color32::from_rgb(0x2F, 0x62, 0x18),
                    badge: Color32::from_rgb(0x77, 0xD2, 0x47),
                    text: Color32::from_rgb(0x1E, 0x1E, 0x1E),
                },
                // 1L / 1R: 8C01 = 84837B -> glossy neutral silver grey
                Self::LeftThumb | Self::RightThumb => KeyPalette {
                    top: Color32::from_rgb(0xC8, 0xC8, 0xC4),
                    mid: Color32::from_rgb(0xB4, 0xB4, 0xB0),
                    bot: Color32::from_rgb(0x9A, 0x9A, 0x96),
                    active: Color32::from_rgb(0x52, 0x52, 0x50),
                    badge: Color32::from_rgb(0xB4, 0xB4, 0xB0),
                    text: Color32::from_rgb(0x1E, 0x1E, 0x1E),
                },
            },
            KeyboardColorScheme::TwoColours => {
                if self.is_left() {
                    KeyPalette {
                        top: Color32::from_rgb(0x6C, 0xB8, 0xF5),
                        mid: Color32::from_rgb(0x46, 0x9C, 0xE6),
                        bot: Color32::from_rgb(0x2E, 0x80, 0xCC),
                        active: Color32::from_rgb(0x17, 0x48, 0x7A),
                        badge: Color32::from_rgb(0x46, 0x9C, 0xE6),
                        text: Color32::from_rgb(0x14, 0x14, 0x14),
                    }
                } else {
                    KeyPalette {
                        top: Color32::from_rgb(0x98, 0xDF, 0x70),
                        mid: Color32::from_rgb(0x74, 0xC8, 0x4C),
                        bot: Color32::from_rgb(0x58, 0xAA, 0x34),
                        active: Color32::from_rgb(0x2A, 0x5F, 0x18),
                        badge: Color32::from_rgb(0x74, 0xC8, 0x4C),
                        text: Color32::from_rgb(0x14, 0x14, 0x14),
                    }
                }
            }
            KeyboardColorScheme::OneColour => KeyPalette {
                top: Color32::from_rgb(0xEC, 0xEE, 0xF0),
                mid: Color32::from_rgb(0xDC, 0xE0, 0xE4),
                bot: Color32::from_rgb(0xC2, 0xC7, 0xCE),
                active: Color32::from_rgb(0x2C, 0x6E, 0xC8),
                badge: Color32::from_rgb(0xD0, 0xD5, 0xDC),
                text: Color32::from_rgb(0x20, 0x20, 0x20),
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct KeyPalette {
    pub top: Color32,
    pub mid: Color32,
    pub bot: Color32,
    pub active: Color32,
    pub badge: Color32,
    pub text: Color32,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct KeyCap {
    pub id: &'static str,
    pub label: &'static str,
    pub shift_label: Option<&'static str>,
    pub ch: Option<char>,
    pub shift_ch: Option<char>,
    pub x: f32,      // Left position in key units (0..15 for main, 0..4 for numpad)
    pub y: f32,      // Top row in key units (0..5)
    pub w: f32,      // Width in key units
    pub h: f32,      // Height in key units (1.0 normally, 2.0 for Numpad + and Enter)
    pub zone: FingerZone,
    pub base_pos: bool, // RapidTyping black border around A S D F, J K L ;, and 4 5 6 +
    pub is_numpad: bool,
}

impl KeyCap {
    pub fn center_units(&self) -> (f32, f32) {
        (self.x + self.w * 0.5, self.y + self.h * 0.5)
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ActiveKeyGuide {
    pub primary_key_id: &'static str,
    pub primary_zone: FingerZone,
    pub primary_badge: String,
    pub shift_key_id: Option<&'static str>,
    pub shift_zone: Option<FingerZone>,
    pub is_numpad: bool,
    pub is_backspace: bool,
}

pub fn build_main_keys() -> Vec<KeyCap> {
    let mut keys = Vec::with_capacity(64);
    let mut add_row = |row: usize, specs: &[(&'static str, &'static str, Option<&'static str>, Option<char>, Option<char>, f32, FingerZone, bool)]| {
        let mut x = 0.0_f32;
        for &(id, label, shift_label, ch, shift_ch, w, zone, base_pos) in specs {
            keys.push(KeyCap {
                id,
                label,
                shift_label,
                ch,
                shift_ch,
                x,
                y: row as f32,
                w,
                h: 1.0,
                zone,
                base_pos,
                is_numpad: false,
            });
            x += w;
        }
    };

    // Row 0: Numbers (sum = 15.0)
    add_row(0, &[
        ("Backquote", "`", Some("~"), Some('`'), Some('~'), 1.0, FingerZone::LeftLittle, false),
        ("Digit1", "1", Some("!"), Some('1'), Some('!'), 1.0, FingerZone::LeftLittle, false),
        ("Digit2", "2", Some("@"), Some('2'), Some('@'), 1.0, FingerZone::LeftRing, false),
        ("Digit3", "3", Some("#"), Some('3'), Some('#'), 1.0, FingerZone::LeftMiddle, false),
        ("Digit4", "4", Some("$"), Some('4'), Some('$'), 1.0, FingerZone::LeftIndex, false),
        ("Digit5", "5", Some("%"), Some('5'), Some('%'), 1.0, FingerZone::LeftIndex, false),
        ("Digit6", "6", Some("^"), Some('6'), Some('^'), 1.0, FingerZone::RightIndex, false),
        ("Digit7", "7", Some("&"), Some('7'), Some('&'), 1.0, FingerZone::RightIndex, false),
        ("Digit8", "8", Some("*"), Some('8'), Some('*'), 1.0, FingerZone::RightMiddle, false),
        ("Digit9", "9", Some("("), Some('9'), Some('('), 1.0, FingerZone::RightRing, false),
        ("Digit0", "0", Some(")"), Some('0'), Some(')'), 1.0, FingerZone::RightLittle, false),
        ("Minus", "-", Some("_"), Some('-'), Some('_'), 1.0, FingerZone::RightLittle, false),
        ("Equal", "=", Some("+"), Some('='), Some('+'), 1.0, FingerZone::RightLittle, false),
        ("Backspace", "Back Space", None, None, None, 2.0, FingerZone::RightLittle, false),
    ]);

    // Row 1: Top row (sum = 15.0)
    add_row(1, &[
        ("Tab", "Tab", None, Some('\t'), None, 1.5, FingerZone::LeftLittle, false),
        ("KeyQ", "Q", None, Some('q'), Some('Q'), 1.0, FingerZone::LeftLittle, false),
        ("KeyW", "W", None, Some('w'), Some('W'), 1.0, FingerZone::LeftRing, false),
        ("KeyE", "E", None, Some('e'), Some('E'), 1.0, FingerZone::LeftMiddle, false),
        ("KeyR", "R", None, Some('r'), Some('R'), 1.0, FingerZone::LeftIndex, false),
        ("KeyT", "T", None, Some('t'), Some('T'), 1.0, FingerZone::LeftIndex, false),
        ("KeyY", "Y", None, Some('y'), Some('Y'), 1.0, FingerZone::RightIndex, false),
        ("KeyU", "U", None, Some('u'), Some('U'), 1.0, FingerZone::RightIndex, false),
        ("KeyI", "I", None, Some('i'), Some('I'), 1.0, FingerZone::RightMiddle, false),
        ("KeyO", "O", None, Some('o'), Some('O'), 1.0, FingerZone::RightRing, false),
        ("KeyP", "P", None, Some('p'), Some('P'), 1.0, FingerZone::RightLittle, false),
        ("BracketLeft", "[", Some("{"), Some('['), Some('{'), 1.0, FingerZone::RightLittle, false),
        ("BracketRight", "]", Some("}"), Some(']'), Some('}'), 1.0, FingerZone::RightLittle, false),
        ("Backslash", "\\", Some("|"), Some('\\'), Some('|'), 1.5, FingerZone::RightLittle, false),
    ]);

    // Row 2: Home row (sum = 15.0) — A S D F and J K L ; have base_pos = true!
    add_row(2, &[
        ("CapsLock", "Caps Lock", None, None, None, 1.75, FingerZone::LeftLittle, false),
        ("KeyA", "A", None, Some('a'), Some('A'), 1.0, FingerZone::LeftLittle, true),
        ("KeyS", "S", None, Some('s'), Some('S'), 1.0, FingerZone::LeftRing, true),
        ("KeyD", "D", None, Some('d'), Some('D'), 1.0, FingerZone::LeftMiddle, true),
        ("KeyF", "F", None, Some('f'), Some('F'), 1.0, FingerZone::LeftIndex, true),
        ("KeyG", "G", None, Some('g'), Some('G'), 1.0, FingerZone::LeftIndex, false),
        ("KeyH", "H", None, Some('h'), Some('H'), 1.0, FingerZone::RightIndex, false),
        ("KeyJ", "J", None, Some('j'), Some('J'), 1.0, FingerZone::RightIndex, true),
        ("KeyK", "K", None, Some('k'), Some('K'), 1.0, FingerZone::RightMiddle, true),
        ("KeyL", "L", None, Some('l'), Some('L'), 1.0, FingerZone::RightRing, true),
        ("Semicolon", ";", Some(":"), Some(';'), Some(':'), 1.0, FingerZone::RightLittle, true),
        ("Quote", "'", Some("\""), Some('\''), Some('"'), 1.0, FingerZone::RightLittle, false),
        ("Enter", "Enter", None, Some('\n'), None, 2.25, FingerZone::RightLittle, false),
    ]);

    // Row 3: Bottom row (sum = 15.0)
    add_row(3, &[
        ("ShiftLeft", "Shift", None, None, None, 2.25, FingerZone::LeftLittle, false),
        ("KeyZ", "Z", None, Some('z'), Some('Z'), 1.0, FingerZone::LeftLittle, false),
        ("KeyX", "X", None, Some('x'), Some('X'), 1.0, FingerZone::LeftRing, false),
        ("KeyC", "C", None, Some('c'), Some('C'), 1.0, FingerZone::LeftMiddle, false),
        ("KeyV", "V", None, Some('v'), Some('V'), 1.0, FingerZone::LeftIndex, false),
        ("KeyB", "B", None, Some('b'), Some('B'), 1.0, FingerZone::LeftIndex, false),
        ("KeyN", "N", None, Some('n'), Some('N'), 1.0, FingerZone::RightIndex, false),
        ("KeyM", "M", None, Some('m'), Some('M'), 1.0, FingerZone::RightIndex, false),
        ("Comma", ",", Some("<"), Some(','), Some('<'), 1.0, FingerZone::RightMiddle, false),
        ("Period", ".", Some(">"), Some('.'), Some('>'), 1.0, FingerZone::RightRing, false),
        ("Slash", "/", Some("?"), Some('/'), Some('?'), 1.0, FingerZone::RightLittle, false),
        ("ShiftRight", "Shift", None, None, None, 2.75, FingerZone::RightLittle, false),
    ]);

    // Row 4: Modifier & Spacebar row (sum = 15.0)
    add_row(4, &[
        ("ControlLeft", "Ctrl", None, None, None, 1.25, FingerZone::LeftLittle, false),
        ("MetaLeft", "Win", None, None, None, 1.25, FingerZone::LeftLittle, false),
        ("AltLeft", "Alt", None, None, None, 1.25, FingerZone::LeftMiddle, false),
        ("Space", "", None, Some(' '), None, 6.25, FingerZone::RightThumb, false),
        ("AltRight", "AltGr", None, None, None, 1.25, FingerZone::RightRing, false),
        ("MetaRight", "Win", None, None, None, 1.25, FingerZone::RightLittle, false),
        ("ContextMenu", "Menu", None, None, None, 1.25, FingerZone::RightLittle, false),
        ("ControlRight", "Ctrl", None, None, None, 1.25, FingerZone::RightLittle, false),
    ]);

    keys
}

pub fn build_numpad_keys() -> Vec<KeyCap> {
    vec![
        KeyCap { id: "NumLock", label: "Num\nLock", shift_label: None, ch: None, shift_ch: None, x: 0.0, y: 0.0, w: 1.0, h: 1.0, zone: FingerZone::RightIndex, base_pos: false, is_numpad: true },
        KeyCap { id: "NumpadDivide", label: "/", shift_label: None, ch: Some('/'), shift_ch: None, x: 1.0, y: 0.0, w: 1.0, h: 1.0, zone: FingerZone::RightMiddle, base_pos: false, is_numpad: true },
        KeyCap { id: "NumpadMultiply", label: "*", shift_label: None, ch: Some('*'), shift_ch: None, x: 2.0, y: 0.0, w: 1.0, h: 1.0, zone: FingerZone::RightRing, base_pos: false, is_numpad: true },
        KeyCap { id: "NumpadSubtract", label: "-", shift_label: None, ch: Some('-'), shift_ch: None, x: 3.0, y: 0.0, w: 1.0, h: 1.0, zone: FingerZone::RightLittle, base_pos: false, is_numpad: true },

        KeyCap { id: "Numpad7", label: "7", shift_label: None, ch: Some('7'), shift_ch: None, x: 0.0, y: 1.0, w: 1.0, h: 1.0, zone: FingerZone::RightIndex, base_pos: false, is_numpad: true },
        KeyCap { id: "Numpad8", label: "8", shift_label: None, ch: Some('8'), shift_ch: None, x: 1.0, y: 1.0, w: 1.0, h: 1.0, zone: FingerZone::RightMiddle, base_pos: false, is_numpad: true },
        KeyCap { id: "Numpad9", label: "9", shift_label: None, ch: Some('9'), shift_ch: None, x: 2.0, y: 1.0, w: 1.0, h: 1.0, zone: FingerZone::RightRing, base_pos: false, is_numpad: true },
        KeyCap { id: "NumpadAdd", label: "+", shift_label: None, ch: Some('+'), shift_ch: None, x: 3.0, y: 1.0, w: 1.0, h: 2.0, zone: FingerZone::RightLittle, base_pos: true, is_numpad: true },

        KeyCap { id: "Numpad4", label: "4", shift_label: None, ch: Some('4'), shift_ch: None, x: 0.0, y: 2.0, w: 1.0, h: 1.0, zone: FingerZone::RightIndex, base_pos: true, is_numpad: true },
        KeyCap { id: "Numpad5", label: "5", shift_label: None, ch: Some('5'), shift_ch: None, x: 1.0, y: 2.0, w: 1.0, h: 1.0, zone: FingerZone::RightMiddle, base_pos: true, is_numpad: true },
        KeyCap { id: "Numpad6", label: "6", shift_label: None, ch: Some('6'), shift_ch: None, x: 2.0, y: 2.0, w: 1.0, h: 1.0, zone: FingerZone::RightRing, base_pos: true, is_numpad: true },

        KeyCap { id: "Numpad1", label: "1", shift_label: None, ch: Some('1'), shift_ch: None, x: 0.0, y: 3.0, w: 1.0, h: 1.0, zone: FingerZone::RightIndex, base_pos: false, is_numpad: true },
        KeyCap { id: "Numpad2", label: "2", shift_label: None, ch: Some('2'), shift_ch: None, x: 1.0, y: 3.0, w: 1.0, h: 1.0, zone: FingerZone::RightMiddle, base_pos: false, is_numpad: true },
        KeyCap { id: "Numpad3", label: "3", shift_label: None, ch: Some('3'), shift_ch: None, x: 2.0, y: 3.0, w: 1.0, h: 1.0, zone: FingerZone::RightRing, base_pos: false, is_numpad: true },
        KeyCap { id: "NumpadEnter", label: "Enter", shift_label: None, ch: Some('\n'), shift_ch: None, x: 3.0, y: 3.0, w: 1.0, h: 2.0, zone: FingerZone::RightLittle, base_pos: false, is_numpad: true },

        KeyCap { id: "Numpad0", label: "0", shift_label: None, ch: Some('0'), shift_ch: None, x: 0.0, y: 4.0, w: 2.0, h: 1.0, zone: FingerZone::RightThumb, base_pos: false, is_numpad: true },
        KeyCap { id: "NumpadDecimal", label: ".", shift_label: None, ch: Some('.'), shift_ch: None, x: 2.0, y: 4.0, w: 1.0, h: 1.0, zone: FingerZone::RightRing, base_pos: false, is_numpad: true },
    ]
}

pub fn resolve_key_guide(
    main_keys: &[KeyCap],
    numpad_keys: &[KeyCap],
    target_char: Option<char>,
    prefer_numpad: bool,
    need_backspace: bool,
) -> Option<ActiveKeyGuide> {
    if need_backspace {
        return Some(ActiveKeyGuide {
            primary_key_id: "Backspace",
            primary_zone: FingerZone::RightLittle,
            primary_badge: "Back Space".into(),
            shift_key_id: None,
            shift_zone: None,
            is_numpad: false,
            is_backspace: true,
        });
    }

    let ch = target_char?;

    if prefer_numpad {
        if let Some(nk) = numpad_keys.iter().find(|k| k.ch == Some(ch)) {
            return Some(ActiveKeyGuide {
                primary_key_id: nk.id,
                primary_zone: nk.zone,
                primary_badge: if ch == '\n' { "Enter".into() } else { ch.to_string() },
                shift_key_id: None,
                shift_zone: None,
                is_numpad: true,
                is_backspace: false,
            });
        }
    }

    for k in main_keys {
        if k.ch == Some(ch) {
            let badge = match ch {
                ' ' => "Space".into(),
                '\n' => "Enter".into(),
                '\t' => "Tab".into(),
                other => other.to_string(),
            };
            return Some(ActiveKeyGuide {
                primary_key_id: k.id,
                primary_zone: k.zone,
                primary_badge: badge,
                shift_key_id: None,
                shift_zone: None,
                is_numpad: false,
                is_backspace: false,
            });
        }
        if k.shift_ch == Some(ch) {
            let (shift_key_id, shift_zone) = if k.zone.is_left() {
                (Some("ShiftRight"), Some(FingerZone::RightLittle))
            } else {
                (Some("ShiftLeft"), Some(FingerZone::LeftLittle))
            };
            return Some(ActiveKeyGuide {
                primary_key_id: k.id,
                primary_zone: k.zone,
                primary_badge: ch.to_string(),
                shift_key_id,
                shift_zone,
                is_numpad: false,
                is_backspace: false,
            });
        }
    }

    None
}
