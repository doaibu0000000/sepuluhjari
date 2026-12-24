import React from "react";
import {
  ActiveTab,
  AppSettings,
  Course,
  KeyStatEntry,
  Lesson,
  LessonResult,
  PersistedData,
} from "./types";
import { BUILTIN_COURSES } from "./data/courses";
import { resolveActiveKeyTarget } from "./data/keyboardLayout";
import { soundEngine } from "./utils/sound";
import {
  createDefaultPersistedData,
  loadPersistedData,
  savePersistedData,
} from "./utils/storage";
import { TitleBar } from "./components/TitleBar";
import { LessonToolbar } from "./components/LessonToolbar";
import { TypingCanvas } from "./components/TypingCanvas";
import { FingerHintBar } from "./components/FingerHintBar";
import { VirtualKeyboard } from "./components/VirtualKeyboard";
import { ResultModal } from "./components/ResultModal";
import { StatisticsView } from "./components/StatisticsView";
import { LessonEditorView } from "./components/LessonEditorView";
import { SettingsDrawer } from "./components/SettingsDrawer";

function computeRating(
  wpm: number,
  accuracy: number,
  goalWpm: number,
  goalAcc: number
): LessonResult["rating"] {
  if (accuracy >= goalAcc && wpm >= goalWpm) return "excellent";
  if (accuracy >= goalAcc - 3 && wpm >= goalWpm * 0.75) return "good";
  if (accuracy >= 85) return "ok";
  return "try-again";
}

export const App: React.FC = () => {
  const [data, setData] = React.useState<PersistedData>(() =>
    createDefaultPersistedData("agung")
  );
  const [hydrated, setHydrated] = React.useState(false);

  const [activeTab, setActiveTab] = React.useState<ActiveTab>("lesson");
  const [settingsOpen, setSettingsOpen] = React.useState(false);

  // Typing Session State
  const [cursorIndex, setCursorIndex] = React.useState(0);
  const [charStates, setCharStates] = React.useState<Array<"pending" | "ok" | "err">>([]);
  const [isStarted, setIsStarted] = React.useState(false);
  const [isPaused, setIsPaused] = React.useState(false);
  const [elapsedMs, setElapsedMs] = React.useState(0);
  const [errorCount, setErrorCount] = React.useState(0);
  const [correctCount, setCorrectCount] = React.useState(0);
  const [errorFlashTick, setErrorFlashTick] = React.useState(0);
  const [hopTick, setHopTick] = React.useState(0);
  const [pressedKeyId, setPressedKeyId] = React.useState<string | null>(null);
  const [pressedErrorKeyId, setPressedErrorKeyId] = React.useState<string | null>(null);
  const [latestResult, setLatestResult] = React.useState<LessonResult | null>(null);

  const lastTickRef = React.useRef<number | null>(null);
  const lastKeyTimeRef = React.useRef<number | null>(null);
  const keyStatsRef = React.useRef<Record<string, KeyStatEntry>>({});
  const slowCountRef = React.useRef<number>(0);

  // Hydrate persisted state on mount
  React.useEffect(() => {
    let mounted = true;
    loadPersistedData().then((loaded) => {
      if (mounted) {
        setData(loaded);
        setHydrated(true);
      }
    });
    return () => {
      mounted = false;
    };
  }, []);

  // Persist whenever state changes after hydration
  React.useEffect(() => {
    if (!hydrated) return;
    savePersistedData(data);
  }, [data, hydrated]);

  // Merge built-in courses (with any edited overrides) + custom courses
  const allCourses: Course[] = React.useMemo(() => {
    const builtInMerged = BUILTIN_COURSES.map((course) => ({
      ...course,
      lessons: course.lessons.map((lesson) => ({
        ...lesson,
        ...(data.editedBuiltInLessons[lesson.id] ?? {}),
      })),
    }));
    return [...builtInMerged, ...data.customCourses];
  }, [data.customCourses, data.editedBuiltInLessons]);

  const activeCourse = React.useMemo(
    () => allCourses.find((c) => c.id === data.activeCourseId) ?? allCourses[0],
    [allCourses, data.activeCourseId]
  );

  const activeLesson = React.useMemo(
    () =>
      activeCourse.lessons.find((l) => l.id === data.activeLessonId) ??
      activeCourse.lessons[0],
    [activeCourse, data.activeLessonId]
  );

  const activeStudent = React.useMemo(
    () =>
      data.students.find((s) => s.id === data.activeStudentId) ?? data.students[0],
    [data.students, data.activeStudentId]
  );

  const studentResults = React.useMemo(
    () => data.results.filter((r) => r.studentId === activeStudent.id),
    [data.results, activeStudent.id]
  );

  const completedLessonIds = React.useMemo(
    () => new Set(studentResults.map((r) => r.lessonId)),
    [studentResults]
  );

  // Reset typing session helper
  const resetSession = React.useCallback((lessonText: string) => {
    setCursorIndex(0);
    setCharStates(new Array(lessonText.length).fill("pending"));
    setIsStarted(false);
    setIsPaused(false);
    setElapsedMs(0);
    setErrorCount(0);
    setCorrectCount(0);
    setLatestResult(null);
    lastTickRef.current = null;
    lastKeyTimeRef.current = null;
    keyStatsRef.current = {};
    slowCountRef.current = 0;
  }, []);

  React.useEffect(() => {
    resetSession(activeLesson.text);
  }, [activeLesson.id, activeLesson.text, resetSession]);

  // Accurate high-resolution timer while typing and not paused
  React.useEffect(() => {
    if (!isStarted || isPaused || latestResult || activeTab !== "lesson") {
      lastTickRef.current = null;
      return;
    }
    lastTickRef.current = performance.now();
    const timer = window.setInterval(() => {
      const now = performance.now();
      if (lastTickRef.current !== null) {
        const delta = now - lastTickRef.current;
        setElapsedMs((prev) => prev + delta);
      }
      lastTickRef.current = now;
    }, 100);
    return () => window.clearInterval(timer);
  }, [isStarted, isPaused, latestResult, activeTab]);

  // Live metrics
  const elapsedSec = elapsedMs / 1000;
  const liveCpm = elapsedSec >= 0.5 ? Math.round((correctCount / elapsedSec) * 60) : 0;
  const liveWpm = Math.round(liveCpm / 5);
  const totalAttempts = correctCount + errorCount;
  const liveAccuracy =
    totalAttempts > 0 ? Math.max(0, Math.round((correctCount / totalAttempts) * 100)) : 100;

  const expectedChar = activeLesson.text[cursorIndex];
  const activeKeyTarget = React.useMemo(
    () => resolveActiveKeyTarget(expectedChar, Boolean(activeLesson.isNumpad)),
    [expectedChar, activeLesson.isNumpad]
  );

  // Complete lesson handler
  const finishLesson = React.useCallback(
    (finalCorrect: number, finalErrors: number, finalElapsedMs: number) => {
      const sec = Math.max(1, finalElapsedMs / 1000);
      const cpm = Math.round((finalCorrect / sec) * 60);
      const wpm = Math.round(cpm / 5);
      const attempts = finalCorrect + finalErrors;
      const accuracy =
        attempts > 0 ? Math.max(0, Math.round((finalCorrect / attempts) * 100)) : 100;
      const slowdownPercent =
        activeLesson.text.length > 0
          ? Math.min(100, Math.round((slowCountRef.current / activeLesson.text.length) * 100))
          : 0;
      const rating = computeRating(
        wpm,
        accuracy,
        activeLesson.goalWpm,
        activeLesson.goalAccuracy
      );

      const res: LessonResult = {
        id: `res-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
        studentId: activeStudent.id,
        courseId: activeCourse.id,
        courseTitle: activeCourse.title,
        lessonId: activeLesson.id,
        lessonTitle: activeLesson.title,
        timestamp: Date.now(),
        durationSec: Math.round(sec),
        totalChars: activeLesson.text.length,
        correctChars: finalCorrect,
        errorCount: finalErrors,
        wpm,
        cpm,
        accuracy,
        slowdownPercent,
        rating,
        keyStats: { ...keyStatsRef.current },
      };

      setLatestResult(res);
      setIsStarted(false);
      setData((prev) => ({
        ...prev,
        results: [...prev.results, res],
      }));

      if (data.settings.soundEnabled) {
        soundEngine.playComplete(rating === "excellent" || rating === "good");
      }
    },
    [activeCourse, activeLesson, activeStudent.id, data.settings.soundEnabled]
  );

  // Global keyboard handler during active typing lesson
  React.useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (activeTab !== "lesson" || settingsOpen || latestResult) return;

      // Ignore if focused inside an input/textarea
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;

      // Ctrl+R restarts lesson
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "r") {
        e.preventDefault();
        resetSession(activeLesson.text);
        return;
      }

      // Escape toggles pause
      if (e.key === "Escape") {
        e.preventDefault();
        if (isStarted) {
          setIsPaused((p) => !p);
        }
        return;
      }

      // Ignore pure modifiers & system shortcuts
      if (
        e.ctrlKey ||
        e.altKey ||
        e.metaKey ||
        [
          "Shift",
          "Control",
          "Alt",
          "Meta",
          "CapsLock",
          "NumLock",
          "ScrollLock",
          "ArrowLeft",
          "ArrowRight",
          "ArrowUp",
          "ArrowDown",
          "Home",
          "End",
          "PageUp",
          "PageDown",
          "Insert",
          "Delete",
          "F1",
          "F2",
          "F3",
          "F4",
          "F5",
          "F6",
          "F7",
          "F8",
          "F9",
          "F10",
          "F11",
          "F12",
        ].includes(e.key)
      ) {
        return;
      }

      // Prevent spacebar from scrolling or clicking buttons
      if (e.key === " " || e.key === "Tab" || e.key === "Backspace") {
        e.preventDefault();
      }

      // If paused, pressing any printable key resumes!
      if (isPaused) {
        setIsPaused(false);
        return;
      }

      // Backspace in non-strict mode
      if (e.key === "Backspace") {
        if (!data.settings.strictMode && cursorIndex > 0) {
          const prevIdx = cursorIndex - 1;
          setCursorIndex(prevIdx);
          setCharStates((prev) => {
            const next = [...prev];
            next[prevIdx] = "pending";
            return next;
          });
        }
        return;
      }

      let typedChar: string | null = null;
      if (e.key === "Enter") {
        typedChar = "\n";
      } else if (e.key.length === 1) {
        typedChar = e.key;
      }
      if (typedChar === null) return;

      const targetChar = activeLesson.text[cursorIndex];
      if (targetChar === undefined) return;

      const now = performance.now();
      let nextElapsedMs = elapsedMs;
      if (!isStarted) {
        setIsStarted(true);
        lastTickRef.current = now;
        lastKeyTimeRef.current = now;
      } else if (lastTickRef.current !== null) {
        nextElapsedMs = elapsedMs + (now - lastTickRef.current);
      }

      const delayMs = lastKeyTimeRef.current ? now - lastKeyTimeRef.current : 0;
      lastKeyTimeRef.current = now;

      // Track slowdown threshold (> 750ms between consecutive characters)
      if (delayMs > 750 && cursorIndex > 0) {
        slowCountRef.current += 1;
      }

      if (!keyStatsRef.current[targetChar]) {
        keyStatsRef.current[targetChar] = { hits: 0, errors: 0, totalDelayMs: 0 };
      }

      const isMatch = typedChar === targetChar;

      if (isMatch) {
        keyStatsRef.current[targetChar].hits += 1;
        keyStatsRef.current[targetChar].totalDelayMs += delayMs;

        const nextCorrect = correctCount + 1;
        setCorrectCount(nextCorrect);

        if (data.settings.soundEnabled) {
          soundEngine.playKeyClick(typedChar === " ");
        }

        // Visual key press pulse
        setPressedKeyId(e.code);
        window.setTimeout(() => setPressedKeyId((cur) => (cur === e.code ? null : cur)), 110);

        // Cheerful mascot hop every 4 correct keys
        if (nextCorrect % 4 === 0) {
          setHopTick((n) => n + 1);
        }

        setCharStates((prev) => {
          const next = [...prev];
          next[cursorIndex] = "ok";
          return next;
        });

        const nextIdx = cursorIndex + 1;
        setCursorIndex(nextIdx);

        if (nextIdx >= activeLesson.text.length) {
          finishLesson(nextCorrect, errorCount, nextElapsedMs);
        }
      } else {
        // Typo!
        keyStatsRef.current[targetChar].errors += 1;
        const nextErrors = errorCount + 1;
        setErrorCount(nextErrors);
        setErrorFlashTick((n) => n + 1);

        if (data.settings.soundEnabled) {
          soundEngine.playError();
        }

        setPressedErrorKeyId(e.code);
        window.setTimeout(
          () => setPressedErrorKeyId((cur) => (cur === e.code ? null : cur)),
          220
        );

        if (!data.settings.strictMode) {
          setCharStates((prev) => {
            const next = [...prev];
            next[cursorIndex] = "err";
            return next;
          });
          const nextIdx = cursorIndex + 1;
          setCursorIndex(nextIdx);
          if (nextIdx >= activeLesson.text.length) {
            finishLesson(correctCount, nextErrors, nextElapsedMs);
          }
        }
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [
    activeTab,
    settingsOpen,
    latestResult,
    isPaused,
    isStarted,
    cursorIndex,
    activeLesson,
    correctCount,
    errorCount,
    elapsedMs,
    data.settings.strictMode,
    data.settings.soundEnabled,
    finishLesson,
    resetSession,
  ]);

  // Next lesson calculation
  const nextLessonTarget = React.useMemo(() => {
    const idx = activeCourse.lessons.findIndex((l) => l.id === activeLesson.id);
    if (idx >= 0 && idx + 1 < activeCourse.lessons.length) {
      return { courseId: activeCourse.id, lessonId: activeCourse.lessons[idx + 1].id };
    }
    const cIdx = allCourses.findIndex((c) => c.id === activeCourse.id);
    if (cIdx >= 0 && cIdx + 1 < allCourses.length && allCourses[cIdx + 1].lessons[0]) {
      return {
        courseId: allCourses[cIdx + 1].id,
        lessonId: allCourses[cIdx + 1].lessons[0].id,
      };
    }
    return null;
  }, [activeCourse, activeLesson, allCourses]);

  const updateSettings = (patch: Partial<AppSettings>) => {
    setData((prev) => ({
      ...prev,
      settings: { ...prev.settings, ...patch },
    }));
  };

  const handleSelectCourse = (courseId: string) => {
    const found = allCourses.find((c) => c.id === courseId);
    if (!found) return;
    setData((prev) => ({
      ...prev,
      activeCourseId: found.id,
      activeLessonId: found.lessons[0]?.id ?? prev.activeLessonId,
    }));
  };

  const handleSelectLesson = (lessonId: string) => {
    setData((prev) => ({
      ...prev,
      activeLessonId: lessonId,
    }));
  };

  const handleSaveLesson = (
    courseId: string,
    lesson: Lesson,
    isBuiltInCourse: boolean
  ) => {
    if (isBuiltInCourse) {
      setData((prev) => ({
        ...prev,
        editedBuiltInLessons: {
          ...prev.editedBuiltInLessons,
          [lesson.id]: {
            title: lesson.title,
            text: lesson.text,
            goalWpm: lesson.goalWpm,
            goalAccuracy: lesson.goalAccuracy,
          },
        },
      }));
    } else {
      setData((prev) => ({
        ...prev,
        customCourses: prev.customCourses.map((c) =>
          c.id === courseId
            ? {
                ...c,
                lessons: c.lessons.map((l) => (l.id === lesson.id ? lesson : l)),
              }
            : c
        ),
      }));
    }
  };

  const handleAddCourse = (title: string): Course => {
    const newCourse: Course = {
      id: `custom-course-${Date.now()}`,
      title,
      description: "Kursus buatan pengguna",
      language: data.settings.language,
      isCustom: true,
      lessons: [
        {
          id: `custom-lesson-${Date.now()}`,
          title: data.settings.language === "id" ? "Pelajaran 1" : "Lesson 1",
          text: "f j d k a s l ; mengetik sepuluh jari dengan lancar dan cepat",
          goalWpm: 30,
          goalAccuracy: 95,
          isCustom: true,
        },
      ],
    };
    setData((prev) => ({
      ...prev,
      customCourses: [...prev.customCourses, newCourse],
    }));
    return newCourse;
  };

  const handleAddLesson = (courseId: string, title: string, text: string): Lesson => {
    const newLesson: Lesson = {
      id: `custom-lesson-${Date.now()}-${Math.random().toString(36).slice(2, 5)}`,
      title,
      text,
      goalWpm: 30,
      goalAccuracy: 95,
      isCustom: true,
    };
    setData((prev) => ({
      ...prev,
      customCourses: prev.customCourses.map((c) =>
        c.id === courseId ? { ...c, lessons: [...c.lessons, newLesson] } : c
      ),
    }));
    return newLesson;
  };

  const handleDeleteLesson = (courseId: string, lessonId: string) => {
    setData((prev) => ({
      ...prev,
      customCourses: prev.customCourses.map((c) =>
        c.id === courseId
          ? { ...c, lessons: c.lessons.filter((l) => l.id !== lessonId) }
          : c
      ),
    }));
  };

  const handleDeleteCourse = (courseId: string) => {
    setData((prev) => ({
      ...prev,
      customCourses: prev.customCourses.filter((c) => c.id !== courseId),
      activeCourseId:
        prev.activeCourseId === courseId ? BUILTIN_COURSES[0].id : prev.activeCourseId,
      activeLessonId:
        prev.activeCourseId === courseId
          ? BUILTIN_COURSES[0].lessons[0].id
          : prev.activeLessonId,
    }));
  };

  const handleAddStudent = (name: string) => {
    const id = `student-${Date.now()}`;
    setData((prev) => ({
      ...prev,
      activeStudentId: id,
      students: [...prev.students, { id, name, createdAt: Date.now() }],
    }));
  };

  const handleClearHistory = () => {
    setData((prev) => ({
      ...prev,
      results: prev.results.filter((r) => r.studentId !== activeStudent.id),
    }));
  };

  return (
    <div className="app-shell">
      <TitleBar
        activeTab={activeTab}
        onSelectTab={(tab) => {
          setActiveTab(tab);
          setSettingsOpen(false);
        }}
        studentName={activeStudent.name}
        language={data.settings.language}
        onOpenSettings={() => setSettingsOpen((o) => !o)}
      />

      {activeTab === "lesson" && (
        <>
          <LessonToolbar
            courses={allCourses}
            activeCourse={activeCourse}
            activeLesson={activeLesson}
            completedLessonIds={completedLessonIds}
            isPaused={isPaused}
            isStarted={isStarted}
            elapsedSeconds={elapsedSec}
            liveWpm={liveWpm}
            liveCpm={liveCpm}
            liveAccuracy={liveAccuracy}
            errorCount={errorCount}
            metricMode={data.settings.toolbarMetric}
            language={data.settings.language}
            onSelectCourse={handleSelectCourse}
            onSelectLesson={handleSelectLesson}
            onTogglePause={() => setIsPaused((p) => !p)}
            onRestart={() => resetSession(activeLesson.text)}
            onChangeMetricMode={(mode) => updateSettings({ toolbarMetric: mode })}
          />

          <TypingCanvas
            text={activeLesson.text}
            cursorIndex={cursorIndex}
            charStates={charStates}
            errorFlashTick={errorFlashTick}
            hopTick={hopTick}
            isStarted={isStarted}
            isPaused={isPaused}
            theme={data.settings.theme}
            language={data.settings.language}
            onResume={() => setIsPaused(false)}
            onFocusCanvas={() => {
              if (document.activeElement instanceof HTMLElement) {
                document.activeElement.blur();
              }
            }}
          />

          <FingerHintBar
            target={activeKeyTarget}
            language={data.settings.language}
            soundEnabled={data.settings.soundEnabled}
            showHands={data.settings.showHands}
            showKeyboard={data.settings.showKeyboard}
            onToggleSound={() =>
              updateSettings({ soundEnabled: !data.settings.soundEnabled })
            }
            onToggleHands={() =>
              updateSettings({ showHands: !data.settings.showHands })
            }
            onToggleKeyboard={() =>
              updateSettings({ showKeyboard: !data.settings.showKeyboard })
            }
          />

          {data.settings.showKeyboard && (
            <VirtualKeyboard
              target={activeKeyTarget}
              pressedKeyId={pressedKeyId}
              pressedErrorKeyId={pressedErrorKeyId}
              showHands={data.settings.showHands}
            />
          )}
        </>
      )}

      {activeTab === "statistics" && (
        <StatisticsView
          studentName={activeStudent.name}
          results={studentResults}
          language={data.settings.language}
          onClearHistory={handleClearHistory}
        />
      )}

      {activeTab === "editor" && (
        <LessonEditorView
          courses={allCourses}
          language={data.settings.language}
          onSaveLesson={handleSaveLesson}
          onAddCourse={handleAddCourse}
          onAddLesson={handleAddLesson}
          onDeleteLesson={handleDeleteLesson}
          onDeleteCourse={handleDeleteCourse}
          onPracticeLesson={(courseId, lessonId) => {
            setData((prev) => ({
              ...prev,
              activeCourseId: courseId,
              activeLessonId: lessonId,
            }));
            setActiveTab("lesson");
          }}
        />
      )}

      {latestResult && (
        <ResultModal
          result={latestResult}
          hasNextLesson={Boolean(nextLessonTarget)}
          language={data.settings.language}
          onTryAgain={() => resetSession(activeLesson.text)}
          onNextLesson={() => {
            if (!nextLessonTarget) return;
            setLatestResult(null);
            setData((prev) => ({
              ...prev,
              activeCourseId: nextLessonTarget.courseId,
              activeLessonId: nextLessonTarget.lessonId,
            }));
          }}
          onViewStats={() => {
            setLatestResult(null);
            setActiveTab("statistics");
          }}
        />
      )}

      <SettingsDrawer
        isOpen={settingsOpen}
        settings={data.settings}
        students={data.students}
        activeStudentId={activeStudent.id}
        onClose={() => setSettingsOpen(false)}
        onUpdateSettings={updateSettings}
        onSelectStudent={(id) => setData((prev) => ({ ...prev, activeStudentId: id }))}
        onAddStudent={handleAddStudent}
      />
    </div>
  );
};
