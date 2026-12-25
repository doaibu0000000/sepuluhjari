use crate::domain::profile::LanguageCode;

pub fn tr(lang: LanguageCode, en: &'static str, id: &'static str) -> &'static str {
    match lang {
        LanguageCode::En => en,
        LanguageCode::Id => id,
    }
}
