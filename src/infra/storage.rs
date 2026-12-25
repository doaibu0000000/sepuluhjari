use crate::domain::metrics::LessonResult;
use crate::domain::profile::{AppSettings, PersistedState, StudentProfile};
use chrono::Utc;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

pub fn os_username() -> String {
    std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "agung".to_string())
}

fn state_path() -> Option<PathBuf> {
    let mut dir = dirs::data_dir()?;
    dir.push("SepuluhJari");
    let _ = fs::create_dir_all(&dir);
    dir.push("sepuluh_jari_state.json");
    Some(dir)
}

pub fn default_state() -> PersistedState {
    let sid = "student-default".to_string();
    PersistedState {
        version: 2,
        active_student_id: sid.clone(),
        students: vec![StudentProfile {
            id: sid,
            name: os_username(),
            group: "Default".into(),
            created_at: Utc::now().timestamp(),
        }],
        active_course_id: "en-1-intro".into(),
        active_lesson_id: "en1-b1".into(),
        settings: AppSettings::default(),
        results: Vec::new(),
        custom_courses: Vec::new(),
        edited_lessons: HashMap::new(),
    }
}

pub fn load_state() -> PersistedState {
    let fallback = default_state();
    let Some(path) = state_path() else {
        return fallback;
    };
    let Ok(raw) = fs::read_to_string(&path) else {
        return fallback;
    };
    match serde_json::from_str::<PersistedState>(&raw) {
        Ok(mut parsed) => {
            if parsed.students.is_empty() {
                parsed.students = fallback.students;
                parsed.active_student_id = fallback.active_student_id;
            }
            parsed
        }
        Err(_) => fallback,
    }
}

pub fn save_state(state: &PersistedState) {
    let Some(path) = state_path() else {
        return;
    };
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let tmp = path.with_extension("json.tmp");
        if fs::write(&tmp, json.as_bytes()).is_ok() {
            let _ = fs::rename(&tmp, &path);
        }
    }
}

pub fn export_results_csv(results: &[LessonResult], path: &PathBuf) -> std::io::Result<()> {
    let mut out = String::from(
        "Date,Course,Lesson,WPM,Net WPM,CPM,KPM,Accuracy %,Errors %,Slowdown %,Duration (s),Rating\n",
    );
    for r in results {
        let dt = chrono::DateTime::from_timestamp(r.timestamp, 0)
            .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
            .unwrap_or_default();
        out.push_str(&format!(
            "\"{}\",\"{}\",\"{}\",{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:?}\n",
            dt,
            r.course_name.replace('"', "'"),
            r.lesson_label.replace('"', "'"),
            r.wpm,
            r.net_wpm,
            r.cpm,
            r.kpm,
            r.accuracy_pct,
            r.errors_pct,
            r.slowdown_pct,
            r.duration_sec,
            r.rating
        ));
    }
    fs::write(path, out)
}
