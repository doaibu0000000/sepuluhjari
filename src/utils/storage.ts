import { invoke } from "@tauri-apps/api/core";
import { AppSettings, PersistedData } from "../types";

const LOCAL_STORAGE_KEY = "sepuluh_jari_state_v1";

export const DEFAULT_SETTINGS: AppSettings = {
  language: "id",
  theme: "sky",
  soundEnabled: true,
  showHands: true,
  showKeyboard: true,
  strictMode: true,
  toolbarMetric: "time",
  targetWpm: 30,
  targetAccuracy: 95,
};

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function getInitialUsername(): Promise<string> {
  if (isTauriRuntime()) {
    try {
      const name = await invoke<string>("get_os_username");
      if (name && name.trim().length > 0) return name.trim();
    } catch {
      // Fallback below
    }
  }
  return "agung";
}

export function createDefaultPersistedData(username: string): PersistedData {
  const defaultId = "student-default";
  return {
    version: 1,
    activeStudentId: defaultId,
    students: [
      {
        id: defaultId,
        name: username,
        createdAt: Date.now(),
      },
    ],
    activeCourseId: "id-intro",
    activeLessonId: "id-intro-1",
    settings: { ...DEFAULT_SETTINGS },
    results: [],
    customCourses: [],
    editedBuiltInLessons: {},
  };
}

export async function loadPersistedData(): Promise<PersistedData> {
  const username = await getInitialUsername();
  const fallback = createDefaultPersistedData(username);

  let raw: string | null = null;
  if (isTauriRuntime()) {
    try {
      raw = await invoke<string | null>("load_app_data");
    } catch {
      raw = null;
    }
  }

  if (!raw && typeof localStorage !== "undefined") {
    raw = localStorage.getItem(LOCAL_STORAGE_KEY);
  }

  if (!raw) return fallback;

  try {
    const parsed = JSON.parse(raw) as Partial<PersistedData>;
    return {
      ...fallback,
      ...parsed,
      settings: {
        ...DEFAULT_SETTINGS,
        ...(parsed.settings ?? {}),
      },
      students:
        Array.isArray(parsed.students) && parsed.students.length > 0
          ? parsed.students
          : fallback.students,
      results: Array.isArray(parsed.results) ? parsed.results : [],
      customCourses: Array.isArray(parsed.customCourses) ? parsed.customCourses : [],
      editedBuiltInLessons: parsed.editedBuiltInLessons ?? {},
    };
  } catch {
    return fallback;
  }
}

export async function savePersistedData(data: PersistedData): Promise<void> {
  const json = JSON.stringify(data, null, 2);
  try {
    if (typeof localStorage !== "undefined") {
      localStorage.setItem(LOCAL_STORAGE_KEY, json);
    }
  } catch {
    // Ignore localStorage quota errors
  }

  if (isTauriRuntime()) {
    try {
      await invoke("save_app_data", { json });
    } catch (err) {
      console.error("Failed to save app data via Tauri:", err);
    }
  }
}
