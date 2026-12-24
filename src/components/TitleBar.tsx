import React from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Menu, Minus, Square, X, Copy } from "lucide-react";
import { ActiveTab, LanguageCode } from "../types";
import { UI_STRINGS } from "../data/i18n";

interface TitleBarProps {
  activeTab: ActiveTab;
  onSelectTab: (tab: ActiveTab) => void;
  studentName: string;
  language: LanguageCode;
  onOpenSettings: () => void;
}

function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export const TitleBar: React.FC<TitleBarProps> = ({
  activeTab,
  onSelectTab,
  studentName,
  language,
  onOpenSettings,
}) => {
  const t = UI_STRINGS[language];
  const [isMaximized, setIsMaximized] = React.useState(false);

  React.useEffect(() => {
    if (!isTauri()) return;
    const win = getCurrentWindow();
    let unlisten: (() => void) | undefined;

    win
      .isMaximized()
      .then(setIsMaximized)
      .catch(() => {});

    win
      .onResized(() => {
        win
          .isMaximized()
          .then(setIsMaximized)
          .catch(() => {});
      })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});

    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const handleMinimize = () => {
    if (isTauri()) getCurrentWindow().minimize().catch(() => {});
  };

  const handleToggleMax = () => {
    if (isTauri()) getCurrentWindow().toggleMaximize().catch(() => {});
  };

  const handleClose = () => {
    if (isTauri()) getCurrentWindow().close().catch(() => {});
  };

  return (
    <header className="titlebar">
      {/* Left 3 RapidTyping-style Icon Tabs */}
      <nav className="titlebar-tabs" aria-label="Main navigation">
        <button
          type="button"
          className={`titlebar-tab ${activeTab === "lesson" ? "active" : ""}`}
          onClick={() => onSelectTab("lesson")}
          title={t.tabLesson}
        >
          {/* Running mascot silhouette matching RapidTyping tab 1 */}
          <svg width="24" height="24" viewBox="0 0 28 28" fill="none">
            <path
              d="M6 19c1.8-1 3.4-2.8 4.4-4.7 1.1-2.1 2.7-3.4 4.8-3.8l1.6-2.8c.4-.7 1.3-.9 2-.5.6.3.9 1 .7 1.7l-.5 1.8c1.5.5 2.7 1.7 3 3.3.2 1-.6 1.8-1.5 1.8h-2.1l2.2 4.4c.3.7 0 1.5-.7 1.8-.7.3-1.5 0-1.8-.7l-2.6-4.7h-2.4l-1.9 4.5c-.3.7-1.1 1-1.8.7-.7-.3-1-1.1-.7-1.8l1.5-3.6-2.5 1.7c-.6.4-1.5.3-1.9-.3-.4-.6-.2-1.4.4-1.8l.4-.2z"
              fill="currentColor"
            />
            <circle cx="19.5" cy="9.2" r="1.1" fill="#3a3a3a" />
          </svg>
        </button>

        <button
          type="button"
          className={`titlebar-tab ${activeTab === "statistics" ? "active" : ""}`}
          onClick={() => onSelectTab("statistics")}
          title={t.tabStats}
        >
          {/* Rising bar chart icon matching RapidTyping tab 2 */}
          <svg width="22" height="22" viewBox="0 0 24 24" fill="none">
            <rect x="3" y="13" width="3.2" height="7" rx="0.6" fill="currentColor" />
            <rect x="8" y="10" width="3.2" height="10" rx="0.6" fill="currentColor" />
            <rect x="13" y="7" width="3.2" height="13" rx="0.6" fill="currentColor" />
            <rect x="18" y="4" width="3.2" height="16" rx="0.6" fill="currentColor" />
            <path
              d="M3.5 10.5L9.5 6.8L14.2 8.2L20 3"
              stroke="currentColor"
              strokeWidth="1.7"
              strokeLinecap="round"
              strokeLinejoin="round"
            />
          </svg>
        </button>

        <button
          type="button"
          className={`titlebar-tab ${activeTab === "editor" ? "active" : ""}`}
          onClick={() => onSelectTab("editor")}
          title={t.tabEditor}
        >
          {/* Lesson Editor pen/document icon matching RapidTyping tab 3 */}
          <svg width="22" height="22" viewBox="0 0 24 24" fill="none">
            <path
              d="M4 19.5L8.2 18.6L19.1 7.7C19.8 7 19.8 5.9 19.1 5.2L18.8 4.9C18.1 4.2 17 4.2 16.3 4.9L5.4 15.8L4 19.5Z"
              stroke="currentColor"
              strokeWidth="1.9"
              strokeLinejoin="round"
            />
            <path
              d="M14.3 6.9L17.1 9.7"
              stroke="currentColor"
              strokeWidth="1.9"
              strokeLinecap="round"
            />
          </svg>
        </button>
      </nav>

      {/* Center Window Title (Draggable Region) */}
      <div
        className="titlebar-drag"
        data-tauri-drag-region
        onDoubleClick={handleToggleMax}
      >
        <img src="/icon.png" alt="" className="titlebar-app-dot" />
        <span data-tauri-drag-region>
          {studentName} - {t.appName}
        </span>
      </div>

      {/* Right Menu + Window Control Buttons */}
      <div className="titlebar-actions">
        <button
          type="button"
          className="titlebar-btn menu-btn"
          onClick={onOpenSettings}
          title={t.menuTitle}
        >
          <Menu size={19} strokeWidth={2.2} />
        </button>

        <button
          type="button"
          className="titlebar-btn"
          onClick={handleMinimize}
          title="Minimize"
        >
          <Minus size={16} strokeWidth={2.2} />
        </button>

        <button
          type="button"
          className="titlebar-btn"
          onClick={handleToggleMax}
          title={isMaximized ? "Restore" : "Maximize"}
        >
          {isMaximized ? <Copy size={13} strokeWidth={2.2} /> : <Square size={13} strokeWidth={2.2} />}
        </button>

        <button
          type="button"
          className="titlebar-btn close-btn"
          onClick={handleClose}
          title="Close"
        >
          <X size={17} strokeWidth={2.2} />
        </button>
      </div>
    </header>
  );
};
