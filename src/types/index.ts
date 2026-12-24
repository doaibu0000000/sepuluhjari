export type ActiveTab = "lesson" | "statistics" | "editor";

export type LanguageCode = "id" | "en";

export type ThemeId = "sky" | "forest" | "ocean" | "night" | "minimal";

export type ToolbarMetricMode = "time" | "wpm" | "cpm" | "accuracy";

export type FingerId =
  | "left-pinky"
  | "left-ring"
  | "left-middle"
  | "left-index"
  | "right-index"
  | "right-middle"
  | "right-ring"
  | "right-pinky"
  | "left-thumb"
  | "right-thumb";

export interface Lesson {
  id: string;
  title: string;
  section?: string;
  text: string;
  goalWpm: number;
  goalAccuracy: number;
  isNumpad?: boolean;
  isCustom?: boolean;
}

export interface Course {
  id: string;
  title: string;
  description: string;
  language: LanguageCode | "numpad";
  lessons: Lesson[];
  isCustom?: boolean;
}

export interface KeyStatEntry {
  hits: number;
  errors: number;
  totalDelayMs: number;
}

export interface LessonResult {
  id: string;
  studentId: string;
  courseId: string;
  courseTitle: string;
  lessonId: string;
  lessonTitle: string;
  timestamp: number;
  durationSec: number;
  totalChars: number;
  correctChars: number;
  errorCount: number;
  wpm: number;
  cpm: number;
  accuracy: number;
  slowdownPercent: number;
  rating: "excellent" | "good" | "ok" | "try-again";
  keyStats: Record<string, KeyStatEntry>;
}

export interface StudentProfile {
  id: string;
  name: string;
  createdAt: number;
}

export interface AppSettings {
  language: LanguageCode;
  theme: ThemeId;
  soundEnabled: boolean;
  showHands: boolean;
  showKeyboard: boolean;
  strictMode: boolean; // If true, must type correct key to advance; if false, marks red & advances
  toolbarMetric: ToolbarMetricMode;
  targetWpm: number;
  targetAccuracy: number;
}

export interface PersistedData {
  version: number;
  activeStudentId: string;
  students: StudentProfile[];
  activeCourseId: string;
  activeLessonId: string;
  settings: AppSettings;
  results: LessonResult[];
  customCourses: Course[];
  editedBuiltInLessons: Record<string, Partial<Lesson>>;
}
