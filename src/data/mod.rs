pub mod courses_en;
pub mod courses_id;
pub mod i18n;

use crate::domain::course::Course;
use crate::domain::profile::PersistedState;

pub fn load_builtin_courses(include_id: bool) -> Vec<Course> {
    let mut out = courses_en::english_courses();
    if include_id {
        out.extend(courses_id::indonesian_courses());
    }
    out
}

pub fn merge_all_courses(persisted: &PersistedState) -> Vec<Course> {
    let base = load_builtin_courses(persisted.settings.show_id_courses);
    let mut out: Vec<Course> = base
        .into_iter()
        .map(|mut c| {
            for l in &mut c.lessons {
                if let Some(edited) = persisted.edited_lessons.get(&l.id) {
                    *l = edited.clone();
                }
            }
            c
        })
        .collect();
    out.extend(persisted.custom_courses.iter().cloned());
    out
}
