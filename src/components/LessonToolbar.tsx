import React from "react";
import {
  BookOpen,
  FileText,
  Pause,
  Play,
  RotateCcw,
  ChevronDown,
  CheckCircle2,
} from "lucide-react";
import { Course, LanguageCode, Lesson, ToolbarMetricMode } from "../types";
import { UI_STRINGS } from "../data/i18n";

interface LessonToolbarProps {
  courses: Course[];
  activeCourse: Course;
  activeLesson: Lesson;
  completedLessonIds: Set<string>;
  isPaused: boolean;
  isStarted: boolean;
  elapsedSeconds: number;
  liveWpm: number;
  liveCpm: number;
  liveAccuracy: number;
  errorCount: number;
  metricMode: ToolbarMetricMode;
  language: LanguageCode;
  onSelectCourse: (courseId: string) => void;
  onSelectLesson: (lessonId: string) => void;
  onTogglePause: () => void;
  onRestart: () => void;
  onChangeMetricMode: (mode: ToolbarMetricMode) => void;
}

function formatClock(totalSeconds: number): string {
  const mins = Math.floor(totalSeconds / 60);
  const secs = Math.floor(totalSeconds % 60);
  return `${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
}

export const LessonToolbar: React.FC<LessonToolbarProps> = ({
  courses,
  activeCourse,
  activeLesson,
  completedLessonIds,
  isPaused,
  isStarted,
  elapsedSeconds,
  liveWpm,
  liveCpm,
  liveAccuracy,
  errorCount,
  metricMode,
  language,
  onSelectCourse,
  onSelectLesson,
  onTogglePause,
  onRestart,
  onChangeMetricMode,
}) => {
  const t = UI_STRINGS[language];
  const [openMenu, setOpenMenu] = React.useState<"course" | "lesson" | "metric" | null>(null);
  const toolbarRef = React.useRef<HTMLDivElement>(null);

  React.useEffect(() => {
    const handleOutside = (e: MouseEvent) => {
      if (toolbarRef.current && !toolbarRef.current.contains(e.target as Node)) {
        setOpenMenu(null);
      }
    };
    window.addEventListener("mousedown", handleOutside);
    return () => window.removeEventListener("mousedown", handleOutside);
  }, []);

  const metricDisplay = React.useMemo(() => {
    switch (metricMode) {
      case "wpm":
        return `${liveWpm} WPM`;
      case "cpm":
        return `${liveCpm} CPM`;
      case "accuracy":
        return `${liveAccuracy}%`;
      case "time":
      default:
        return formatClock(elapsedSeconds);
    }
  }, [metricMode, liveWpm, liveCpm, liveAccuracy, elapsedSeconds]);

  return (
    <div className="lesson-toolbar" ref={toolbarRef}>
      {/* Course Selector */}
      <div className="toolbar-dropdown-wrap">
        <button
          type="button"
          className={`toolbar-select-btn ${openMenu === "course" ? "open" : ""}`}
          onClick={() => setOpenMenu((m) => (m === "course" ? null : "course"))}
        >
          <BookOpen size={18} strokeWidth={2} color="#686d75" />
          <span>{activeCourse.title}</span>
          <ChevronDown size={14} color="#555" />
        </button>

        {openMenu === "course" && (
          <div className="dropdown-menu">
            {courses.map((course) => (
              <button
                key={course.id}
                type="button"
                className={`dropdown-item ${course.id === activeCourse.id ? "selected" : ""}`}
                onClick={() => {
                  onSelectCourse(course.id);
                  setOpenMenu(null);
                }}
              >
                <span>{course.title}</span>
                <span className="dropdown-item-meta">{course.lessons.length}</span>
              </button>
            ))}
          </div>
        )}
      </div>

      {/* Lesson Selector */}
      <div className="toolbar-dropdown-wrap">
        <button
          type="button"
          className={`toolbar-select-btn ${openMenu === "lesson" ? "open" : ""}`}
          onClick={() => setOpenMenu((m) => (m === "lesson" ? null : "lesson"))}
        >
          <FileText size={18} strokeWidth={2} color="#686d75" />
          <span>{activeLesson.title}</span>
          <ChevronDown size={14} color="#555" />
        </button>

        {openMenu === "lesson" && (
          <div className="dropdown-menu" style={{ minWidth: 280 }}>
            {activeCourse.lessons.map((lesson) => {
              const done = completedLessonIds.has(lesson.id);
              return (
                <button
                  key={lesson.id}
                  type="button"
                  className={`dropdown-item ${lesson.id === activeLesson.id ? "selected" : ""}`}
                  onClick={() => {
                    onSelectLesson(lesson.id);
                    setOpenMenu(null);
                  }}
                >
                  <span>{lesson.title}</span>
                  {done && <CheckCircle2 size={15} color="#2ea043" />}
                </button>
              );
            })}
          </div>
        )}
      </div>

      <div className="toolbar-divider" />

      {/* Pause / Resume Button */}
      <button
        type="button"
        className={`toolbar-icon-btn ${isPaused ? "active" : ""}`}
        onClick={onTogglePause}
        title={isPaused ? t.resume : t.pause}
        disabled={!isStarted && !isPaused}
        style={{ opacity: !isStarted && !isPaused ? 0.48 : 1 }}
      >
        {isPaused ? <Play size={18} fill="currentColor" /> : <Pause size={18} fill="currentColor" />}
      </button>

      {/* Green Timer / Live Metric Dropdown */}
      <div className="toolbar-dropdown-wrap">
        <button
          type="button"
          className="toolbar-metric-btn"
          onClick={() => setOpenMenu((m) => (m === "metric" ? null : "metric"))}
        >
          <span>{metricDisplay}</span>
          <ChevronDown size={13} color="#444" />
        </button>

        {openMenu === "metric" && (
          <div className="dropdown-menu" style={{ minWidth: 195 }}>
            {(
              [
                ["time", t.metricTime],
                ["wpm", t.metricWpm],
                ["cpm", t.metricCpm],
                ["accuracy", t.metricAccuracy],
              ] as [ToolbarMetricMode, string][]
            ).map(([mode, label]) => (
              <button
                key={mode}
                type="button"
                className={`dropdown-item ${metricMode === mode ? "selected" : ""}`}
                onClick={() => {
                  onChangeMetricMode(mode);
                  setOpenMenu(null);
                }}
              >
                <span>{label}</span>
              </button>
            ))}
          </div>
        )}
      </div>

      {/* Restart Button */}
      <button
        type="button"
        className="toolbar-icon-btn"
        onClick={onRestart}
        title={`${t.restart} (Ctrl+R)`}
      >
        <RotateCcw size={18} strokeWidth={2.2} />
      </button>

      {/* Compact Live Metrics on the right */}
      <div className="toolbar-live-stats">
        <div className="live-stat-pill">
          <span>WPM</span>
          <strong>{liveWpm}</strong>
        </div>
        <div className="live-stat-pill">
          <span>{t.accuracy}</span>
          <strong>{liveAccuracy}%</strong>
        </div>
        <div className={`live-stat-pill ${errorCount > 0 ? "err" : ""}`}>
          <span>{t.errors}</span>
          <strong>{errorCount}</strong>
        </div>
      </div>
    </div>
  );
};
