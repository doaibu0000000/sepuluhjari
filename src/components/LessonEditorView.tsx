import React from "react";
import { Plus, Upload, Trash2, Play, Save, FolderPlus } from "lucide-react";
import { Course, LanguageCode, Lesson } from "../types";
import { UI_STRINGS } from "../data/i18n";

interface LessonEditorViewProps {
  courses: Course[];
  language: LanguageCode;
  onSaveLesson: (courseId: string, lesson: Lesson, isBuiltInCourse: boolean) => void;
  onAddCourse: (title: string) => Course;
  onAddLesson: (courseId: string, title: string, text: string) => Lesson;
  onDeleteLesson: (courseId: string, lessonId: string) => void;
  onDeleteCourse: (courseId: string) => void;
  onPracticeLesson: (courseId: string, lessonId: string) => void;
}

export const LessonEditorView: React.FC<LessonEditorViewProps> = ({
  courses,
  language,
  onSaveLesson,
  onAddCourse,
  onAddLesson,
  onDeleteLesson,
  onDeleteCourse,
  onPracticeLesson,
}) => {
  const t = UI_STRINGS[language];
  const [selectedCourseId, setSelectedCourseId] = React.useState(courses[0]?.id ?? "");
  const [selectedLessonId, setSelectedLessonId] = React.useState(
    courses[0]?.lessons[0]?.id ?? ""
  );

  const activeCourse =
    courses.find((c) => c.id === selectedCourseId) ?? courses[0];
  const activeLesson =
    activeCourse?.lessons.find((l) => l.id === selectedLessonId) ??
    activeCourse?.lessons[0];

  const [draftTitle, setDraftTitle] = React.useState(activeLesson?.title ?? "");
  const [draftText, setDraftText] = React.useState(activeLesson?.text ?? "");
  const [draftWpm, setDraftWpm] = React.useState(activeLesson?.goalWpm ?? 30);
  const [draftAcc, setDraftAcc] = React.useState(activeLesson?.goalAccuracy ?? 95);
  const [savedNotice, setSavedNotice] = React.useState(false);

  const fileInputRef = React.useRef<HTMLInputElement>(null);

  React.useEffect(() => {
    if (!activeLesson) return;
    setDraftTitle(activeLesson.title);
    setDraftText(activeLesson.text);
    setDraftWpm(activeLesson.goalWpm);
    setDraftAcc(activeLesson.goalAccuracy);
  }, [activeLesson?.id]);

  const handleSave = () => {
    if (!activeCourse || !activeLesson) return;
    const cleaned = draftText.replace(/\r\n/g, " ").replace(/\n+/g, " ").trim();
    if (!cleaned) return;
    onSaveLesson(
      activeCourse.id,
      {
        ...activeLesson,
        title: draftTitle.trim() || activeLesson.title,
        text: cleaned,
        goalWpm: Math.max(5, Math.min(200, Number(draftWpm) || 30)),
        goalAccuracy: Math.max(50, Math.min(100, Number(draftAcc) || 95)),
      },
      !activeCourse.isCustom
    );
    setSavedNotice(true);
    window.setTimeout(() => setSavedNotice(false), 1800);
  };

  const handleCreateCourse = () => {
    const name = window.prompt(
      language === "id" ? "Nama kursus baru:" : "New course name:",
      language === "id" ? "Latihan Kustom Saya" : "My Custom Course"
    );
    if (!name || !name.trim()) return;
    const created = onAddCourse(name.trim());
    setSelectedCourseId(created.id);
    if (created.lessons[0]) setSelectedLessonId(created.lessons[0].id);
  };

  const handleCreateLesson = () => {
    let targetCourse = activeCourse;
    if (!targetCourse || !targetCourse.isCustom) {
      // Ensure a custom course exists so users can freely add lessons anytime
      const existingCustom = courses.find((c) => c.isCustom);
      targetCourse =
        existingCustom ??
        onAddCourse(language === "id" ? "Kursus Kustom" : "Custom Course");
    }
    const created = onAddLesson(
      targetCourse.id,
      language === "id"
        ? `Pelajaran ${targetCourse.lessons.length + 1}`
        : `Lesson ${targetCourse.lessons.length + 1}`,
      "latihan mengetik sepuluh jari dengan cepat dan akurat setiap hari"
    );
    setSelectedCourseId(targetCourse.id);
    setSelectedLessonId(created.id);
  };

  const handleImportTxt = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      const raw = String(reader.result ?? "")
        .replace(/\r\n/g, " ")
        .replace(/\s+/g, " ")
        .trim();
      if (!raw) return;
      let targetCourse = courses.find((c) => c.isCustom);
      if (!targetCourse) {
        targetCourse = onAddCourse(language === "id" ? "Kursus Impor" : "Imported Courses");
      }
      const title = file.name.replace(/\.txt$/i, "");
      const created = onAddLesson(targetCourse.id, title, raw.slice(0, 2000));
      setSelectedCourseId(targetCourse.id);
      setSelectedLessonId(created.id);
    };
    reader.readAsText(file);
    e.target.value = "";
  };

  const wordCount = draftText.trim() ? draftText.trim().split(/\s+/).length : 0;

  return (
    <div className="page-view">
      <div className="page-header">
        <h1>{t.editorTitle}</h1>
        <div style={{ display: "flex", gap: 8 }}>
          <input
            ref={fileInputRef}
            type="file"
            accept=".txt,text/plain"
            style={{ display: "none" }}
            onChange={handleImportTxt}
          />
          <button
            type="button"
            className="secondary-btn"
            onClick={() => fileInputRef.current?.click()}
          >
            <Upload size={15} />
            <span>{t.importTxt}</span>
          </button>

          {activeCourse && activeLesson && (
            <button
              type="button"
              className="primary-btn"
              onClick={() => {
                handleSave();
                onPracticeLesson(activeCourse.id, activeLesson.id);
              }}
            >
              <Play size={15} fill="currentColor" />
              <span>{t.practiceNow}</span>
            </button>
          )}
        </div>
      </div>

      <div className="editor-layout">
        {/* Left Course/Lesson Tree */}
        <aside className="editor-sidebar">
          <div className="editor-sidebar-actions">
            <button type="button" className="secondary-btn" style={{ padding: "5px 10px", fontSize: 12 }} onClick={handleCreateCourse}>
              <FolderPlus size={14} />
              <span>{t.newCourse}</span>
            </button>
            <button type="button" className="secondary-btn" style={{ padding: "5px 10px", fontSize: 12 }} onClick={handleCreateLesson}>
              <Plus size={14} />
              <span>{t.newLesson}</span>
            </button>
          </div>

          <div className="editor-tree">
            {courses.map((course) => (
              <div key={course.id} className="tree-course-group">
                <div
                  className="tree-course-header"
                  onClick={() => {
                    setSelectedCourseId(course.id);
                    if (course.lessons[0]) setSelectedLessonId(course.lessons[0].id);
                  }}
                >
                  <span>{course.title}</span>
                  {course.isCustom && (
                    <button
                      type="button"
                      title={t.delete}
                      style={{
                        border: "none",
                        background: "transparent",
                        color: "#cf222e",
                        cursor: "pointer",
                        padding: 2,
                      }}
                      onClick={(ev) => {
                        ev.stopPropagation();
                        onDeleteCourse(course.id);
                      }}
                    >
                      <Trash2 size={13} />
                    </button>
                  )}
                </div>

                <div className="tree-lesson-list">
                  {course.lessons.map((lesson) => (
                    <button
                      key={lesson.id}
                      type="button"
                      className={`tree-lesson-item ${
                        activeLesson?.id === lesson.id ? "selected" : ""
                      }`}
                      onClick={() => {
                        setSelectedCourseId(course.id);
                        setSelectedLessonId(lesson.id);
                      }}
                    >
                      <span
                        style={{
                          overflow: "hidden",
                          textOverflow: "ellipsis",
                          whiteSpace: "nowrap",
                        }}
                      >
                        {lesson.title}
                      </span>
                      {course.isCustom && course.lessons.length > 1 && (
                        <span
                          role="button"
                          title={t.delete}
                          style={{ color: "#cf222e", paddingLeft: 6 }}
                          onClick={(ev) => {
                            ev.stopPropagation();
                            onDeleteLesson(course.id, lesson.id);
                          }}
                        >
                          <Trash2 size={12} />
                        </span>
                      )}
                    </button>
                  ))}
                </div>
              </div>
            ))}
          </div>
        </aside>

        {/* Right Lesson Form */}
        <section className="editor-main">
          {activeLesson ? (
            <>
              <div className="form-group">
                <label>{t.lessonTitleLabel}</label>
                <input
                  className="form-input"
                  value={draftTitle}
                  onChange={(e) => setDraftTitle(e.target.value)}
                />
              </div>

              <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 14 }}>
                <div className="form-group">
                  <label>{t.goalWpmLabel}</label>
                  <input
                    type="number"
                    className="form-input"
                    min={5}
                    max={200}
                    value={draftWpm}
                    onChange={(e) => setDraftWpm(Number(e.target.value))}
                  />
                </div>
                <div className="form-group">
                  <label>{t.goalAccLabel}</label>
                  <input
                    type="number"
                    className="form-input"
                    min={50}
                    max={100}
                    value={draftAcc}
                    onChange={(e) => setDraftAcc(Number(e.target.value))}
                  />
                </div>
              </div>

              <div className="form-group">
                <label style={{ display: "flex", justifyContent: "space-between" }}>
                  <span>{t.lessonTextLabel}</span>
                  <span style={{ color: "#64748b", fontWeight: 500 }}>
                    {draftText.length} {t.charsCount} • {wordCount} {t.wordsCount}
                  </span>
                </label>
                <textarea
                  className="form-textarea"
                  value={draftText}
                  onChange={(e) => setDraftText(e.target.value)}
                />
              </div>

              <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
                <button type="button" className="primary-btn" onClick={handleSave}>
                  <Save size={15} />
                  <span>{t.saveChanges}</span>
                </button>
                {savedNotice && (
                  <span style={{ color: "#15803d", fontSize: 13, fontWeight: 600 }}>
                    ✓ {t.savedToast}
                  </span>
                )}
              </div>
            </>
          ) : null}
        </section>
      </div>
    </div>
  );
};
