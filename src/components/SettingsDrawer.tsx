import React from "react";
import { X, UserPlus, Check } from "lucide-react";
import { AppSettings, StudentProfile, ThemeId } from "../types";
import { THEME_LABELS, UI_STRINGS } from "../data/i18n";

interface SettingsDrawerProps {
  isOpen: boolean;
  settings: AppSettings;
  students: StudentProfile[];
  activeStudentId: string;
  onClose: () => void;
  onUpdateSettings: (patch: Partial<AppSettings>) => void;
  onSelectStudent: (id: string) => void;
  onAddStudent: (name: string) => void;
}

const THEME_SWATCHES: Record<ThemeId, string> = {
  sky: "linear-gradient(180deg, #77c3f7 0%, #fbf5c4 100%)",
  forest: "linear-gradient(180deg, #88d4ab 0%, #dcecc9 100%)",
  ocean: "linear-gradient(180deg, #4ea8de 0%, #2e86ab 100%)",
  night: "linear-gradient(180deg, #0f172a 0%, #2d3561 100%)",
  minimal: "linear-gradient(180deg, #ffffff 0%, #e5e7eb 100%)",
};

export const SettingsDrawer: React.FC<SettingsDrawerProps> = ({
  isOpen,
  settings,
  students,
  activeStudentId,
  onClose,
  onUpdateSettings,
  onSelectStudent,
  onAddStudent,
}) => {
  const t = UI_STRINGS[settings.language];
  const [newName, setNewName] = React.useState("");

  if (!isOpen) return null;

  const handleAdd = (e: React.FormEvent) => {
    e.preventDefault();
    if (!newName.trim()) return;
    onAddStudent(newName.trim());
    setNewName("");
  };

  return (
    <>
      <div
        style={{
          position: "fixed",
          inset: 0,
          top: 40,
          background: "rgba(0,0,0,0.28)",
          zIndex: 205,
        }}
        onClick={onClose}
      />
      <aside className="settings-drawer" role="dialog" aria-label={t.menuTitle}>
        <div className="settings-header">
          <strong style={{ fontSize: 15 }}>{t.menuTitle}</strong>
          <button
            type="button"
            onClick={onClose}
            style={{
              border: "none",
              background: "transparent",
              cursor: "pointer",
              color: "#4b5563",
              padding: 4,
            }}
          >
            <X size={18} />
          </button>
        </div>

        <div className="settings-body">
          {/* Student Profile */}
          <div className="settings-section">
            <h4>{t.studentProfile}</h4>
            <div style={{ display: "flex", flexDirection: "column", gap: 6, marginBottom: 10 }}>
              {students.map((st) => (
                <button
                  key={st.id}
                  type="button"
                  onClick={() => onSelectStudent(st.id)}
                  style={{
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "space-between",
                    padding: "8px 10px",
                    borderRadius: 6,
                    border:
                      st.id === activeStudentId
                        ? "2px solid #2693f2"
                        : "1px solid #d8dee4",
                    background: st.id === activeStudentId ? "#eef6ff" : "#ffffff",
                    fontSize: 13.5,
                    fontWeight: 600,
                    cursor: "pointer",
                    color: "#1f2328",
                  }}
                >
                  <span>{st.name}</span>
                  {st.id === activeStudentId && <Check size={16} color="#2693f2" />}
                </button>
              ))}
            </div>
            <form onSubmit={handleAdd} style={{ display: "flex", gap: 6 }}>
              <input
                className="form-input"
                style={{ padding: "6px 10px", fontSize: 13 }}
                placeholder={t.studentNamePlaceholder}
                value={newName}
                onChange={(e) => setNewName(e.target.value)}
              />
              <button
                type="submit"
                className="secondary-btn"
                style={{ padding: "6px 10px", fontSize: 12.5, whiteSpace: "nowrap" }}
              >
                <UserPlus size={14} />
                <span>{t.addStudent}</span>
              </button>
            </form>
          </div>

          {/* Language */}
          <div className="settings-section">
            <h4>{t.languageLabel}</h4>
            <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8 }}>
              <button
                type="button"
                className={`theme-chip ${settings.language === "id" ? "active" : ""}`}
                onClick={() => onUpdateSettings({ language: "id" })}
              >
                <span>🇮🇩 Bahasa Indonesia</span>
              </button>
              <button
                type="button"
                className={`theme-chip ${settings.language === "en" ? "active" : ""}`}
                onClick={() => onUpdateSettings({ language: "en" })}
              >
                <span>🇬🇧 English</span>
              </button>
            </div>
          </div>

          {/* Theme */}
          <div className="settings-section">
            <h4>{t.themeLabel}</h4>
            <div className="theme-grid">
              {(["sky", "forest", "ocean", "night", "minimal"] as ThemeId[]).map((tid) => (
                <button
                  key={tid}
                  type="button"
                  className={`theme-chip ${settings.theme === tid ? "active" : ""}`}
                  onClick={() => onUpdateSettings({ theme: tid })}
                >
                  <span
                    className="theme-swatch"
                    style={{ background: THEME_SWATCHES[tid] }}
                  />
                  <span>{THEME_LABELS[settings.language][tid]}</span>
                </button>
              ))}
            </div>
          </div>

          {/* Preferences */}
          <div className="settings-section">
            <h4>{t.preferencesLabel}</h4>

            <label className="toggle-row" style={{ cursor: "pointer" }}>
              <div>
                <div style={{ fontSize: 13, fontWeight: 600 }}>{t.strictModeLabel}</div>
                <div style={{ fontSize: 11.5, color: "#64748b" }}>{t.strictModeDesc}</div>
              </div>
              <input
                type="checkbox"
                checked={settings.strictMode}
                onChange={(e) => onUpdateSettings({ strictMode: e.target.checked })}
              />
            </label>

            <label className="toggle-row" style={{ cursor: "pointer" }}>
              <span style={{ fontSize: 13, fontWeight: 600 }}>{t.showHandsLabel}</span>
              <input
                type="checkbox"
                checked={settings.showHands}
                onChange={(e) => onUpdateSettings({ showHands: e.target.checked })}
              />
            </label>

            <label className="toggle-row" style={{ cursor: "pointer" }}>
              <span style={{ fontSize: 13, fontWeight: 600 }}>{t.showKeyboardLabel}</span>
              <input
                type="checkbox"
                checked={settings.showKeyboard}
                onChange={(e) => onUpdateSettings({ showKeyboard: e.target.checked })}
              />
            </label>

            <label className="toggle-row" style={{ cursor: "pointer" }}>
              <span style={{ fontSize: 13, fontWeight: 600 }}>{t.soundEffectsLabel}</span>
              <input
                type="checkbox"
                checked={settings.soundEnabled}
                onChange={(e) => onUpdateSettings({ soundEnabled: e.target.checked })}
              />
            </label>
          </div>

          {/* About */}
          <div
            style={{
              background: "#f8fafc",
              border: "1px solid #e2e8f0",
              borderRadius: 8,
              padding: 12,
              display: "flex",
              gap: 12,
              alignItems: "center",
            }}
          >
            <img src="/icon.png" alt="Sepuluh Jari" style={{ width: 46, height: 46 }} />
            <div>
              <div style={{ fontSize: 13.5, fontWeight: 700 }}>{t.aboutTitle}</div>
              <div style={{ fontSize: 11.5, color: "#57606a", lineHeight: 1.45, marginTop: 3 }}>
                {t.aboutDesc}
              </div>
            </div>
          </div>
        </div>
      </aside>
    </>
  );
};
