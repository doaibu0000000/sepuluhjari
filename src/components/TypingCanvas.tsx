import React from "react";
import { Play } from "lucide-react";
import { LanguageCode, ThemeId } from "../types";
import { UI_STRINGS } from "../data/i18n";

interface TypingCanvasProps {
  text: string;
  cursorIndex: number;
  charStates: Array<"pending" | "ok" | "err">;
  errorFlashTick: number;
  hopTick: number;
  isStarted: boolean;
  isPaused: boolean;
  theme: ThemeId;
  language: LanguageCode;
  onResume: () => void;
  onFocusCanvas: () => void;
}

const CHAR_CELL_WIDTH = 44;

export const TypingCanvas: React.FC<TypingCanvasProps> = ({
  text,
  cursorIndex,
  charStates,
  errorFlashTick,
  hopTick,
  isStarted,
  isPaused,
  theme,
  language,
  onResume,
  onFocusCanvas,
}) => {
  const t = UI_STRINGS[language];
  const [showErrorFlash, setShowErrorFlash] = React.useState(false);
  const [isHopping, setIsHopping] = React.useState(false);

  React.useEffect(() => {
    if (errorFlashTick === 0) return;
    setShowErrorFlash(true);
    const id = window.setTimeout(() => setShowErrorFlash(false), 260);
    return () => window.clearTimeout(id);
  }, [errorFlashTick]);

  React.useEffect(() => {
    if (hopTick === 0) return;
    setIsHopping(true);
    const id = window.setTimeout(() => setIsHopping(false), 280);
    return () => window.clearTimeout(id);
  }, [hopTick]);

  const progressPercent = text.length > 0 ? Math.min(100, (cursorIndex / text.length) * 100) : 0;

  // Render a generous window around cursorIndex for effortless 60fps performance even on long lessons
  const windowStart = Math.max(0, cursorIndex - 24);
  const windowEnd = Math.min(text.length, cursorIndex + 36);
  const offsetPx = -(cursorIndex - windowStart) * CHAR_CELL_WIDTH;

  const visibleChars = [];
  for (let i = windowStart; i < windowEnd; i++) {
    const ch = text[i];
    const isActive = i === cursorIndex;
    const state = charStates[i] ?? "pending";

    let cls = "typing-char";
    if (isActive) {
      cls += " active";
      if (showErrorFlash) cls += " error-flash";
    } else if (i < cursorIndex) {
      cls += state === "err" ? " typed-err" : " typed-ok";
    } else {
      cls += " upcoming";
    }

    visibleChars.push(
      <span key={i} className={cls}>
        {ch === " " ? (
          isActive ? (
            <span className="space-glyph">␣</span>
          ) : (
            "\u00A0"
          )
        ) : ch === "\n" ? (
          "↵"
        ) : (
          ch
        )}
      </span>
    );
  }

  return (
    <div
      className={`typing-canvas theme-${theme}`}
      onClick={onFocusCanvas}
      role="region"
      aria-label="Typing area"
    >
      {/* Decorative Background Scenery */}
      <div className="scenery-layer">
        {theme === "sky" && (
          <>
            {/* Top-left fluffy cloud */}
            <svg
              className="cloud-float-slow"
              style={{ position: "absolute", top: 20, left: 18, width: 175, height: 74 }}
              viewBox="0 0 180 76"
              fill="none"
            >
              <defs>
                <linearGradient id="cloudGradL" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="0%" stopColor="#ffffff" stopOpacity="0.96" />
                  <stop offset="100%" stopColor="#d8ecfb" stopOpacity="0.88" />
                </linearGradient>
              </defs>
              <path
                d="M16 32c10-9 30-11 45-6 14-12 45-12 60-2 15-4 32 1 38 11 4 7-4 13-18 13H24c-12 0-16-9-8-16z"
                fill="url(#cloudGradL)"
              />
              <path
                d="M28 56c12-6 34-8 52-4 18-8 52-7 68 2 10 5 6 12-10 12H36c-12 0-16-6-8-10z"
                fill="url(#cloudGradL)"
                opacity="0.9"
              />
            </svg>

            {/* Top-right glowing coral sun + clouds (RapidTyping 5.5 iconic corner) */}
            <svg
              className="cloud-float-alt"
              style={{ position: "absolute", top: 14, right: 16, width: 195, height: 88 }}
              viewBox="0 0 200 90"
              fill="none"
            >
              <defs>
                <radialGradient id="sunGlow" cx="50%" cy="50%" r="50%">
                  <stop offset="0%" stopColor="#ff6b57" stopOpacity="1" />
                  <stop offset="55%" stopColor="#ee3b2b" stopOpacity="0.9" />
                  <stop offset="100%" stopColor="#ff8a65" stopOpacity="0" />
                </radialGradient>
                <linearGradient id="cloudGradR" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="0%" stopColor="#ffffff" stopOpacity="0.97" />
                  <stop offset="100%" stopColor="#dceffb" stopOpacity="0.9" />
                </linearGradient>
              </defs>
              <circle cx="150" cy="40" r="34" fill="url(#sunGlow)" />
              <circle cx="150" cy="40" r="19" fill="#f04235" opacity="0.85" />
              <path
                d="M28 36c8-8 25-9 38-4 11-10 34-10 47-2 12-3 26 2 30 10 3 5-3 10-14 10H36c-10 0-13-8-8-14z"
                fill="url(#cloudGradR)"
              />
              <path
                d="M78 58c10-6 26-7 42-4 14-7 40-6 54 2 8 4 5 11-9 11H86c-11 0-14-5-8-9z"
                fill="url(#cloudGradR)"
              />
            </svg>

            {/* Bottom-left cute leaping purple mascot on grassy patch */}
            <div
              className={isHopping ? "mascot-hop" : ""}
              style={{ position: "absolute", bottom: 6, left: 6, width: 136, height: 108 }}
            >
              <svg width="136" height="108" viewBox="0 0 140 112" fill="none">
                {/* Grassy hill */}
                <path d="M0 112 C22 92, 92 86, 134 112 Z" fill="#d4ca73" />
                <path d="M4 112 C26 98, 86 94, 122 112 Z" fill="#89b84a" />
                {/* Grass blades & tiny wildflowers */}
                <path d="M22 103 L18 93 M25 103 L27 94 M92 103 L96 93 M105 105 L110 97" stroke="#538b27" strokeWidth="2" strokeLinecap="round" />
                <circle cx="42" cy="102" r="2.2" fill="#ff7043" />
                <circle cx="76" cy="101" r="2.2" fill="#ffd54f" />
                <circle cx="114" cy="107" r="2" fill="#ffffff" />
                {/* Mascot tail */}
                <path
                  d="M46 66 C26 70, 18 52, 22 40 C24 34, 14 30, 10 35"
                  stroke="#6d69d6"
                  strokeWidth="5"
                  strokeLinecap="round"
                  fill="none"
                />
                <circle cx="10" cy="35" r="4" fill="#9a95f2" />
                {/* Back leg */}
                <path d="M62 72 L52 87 L68 95 L79 95" stroke="#534eb8" strokeWidth="4.5" strokeLinecap="round" strokeLinejoin="round" />
                {/* Front leg */}
                <path d="M69 70 L74 86 L88 94 L97 94" stroke="#6d69d6" strokeWidth="4.5" strokeLinecap="round" strokeLinejoin="round" />
                {/* Body */}
                <ellipse cx="64" cy="64" rx="18" ry="12" transform="rotate(-18 64 64)" fill="#7d78e6" stroke="#4742a8" strokeWidth="1.5" />
                <ellipse cx="66" cy="67" rx="10" ry="6" transform="rotate(-16 66 67)" fill="#b2aff9" />
                {/* Tiny arms */}
                <path d="M77 59 L89 65 L86 70" stroke="#5d58c9" strokeWidth="3.2" strokeLinecap="round" strokeLinejoin="round" />
                {/* Head */}
                <ellipse cx="89" cy="48" rx="11" ry="8.5" transform="rotate(14 89 48)" fill="#8b86ef" stroke="#4742a8" strokeWidth="1.5" />
                {/* Ears */}
                <ellipse cx="84" cy="35" rx="3.4" ry="8.5" transform="rotate(-18 84 35)" fill="#7d78e6" stroke="#4742a8" strokeWidth="1.3" />
                <ellipse cx="91" cy="36" rx="3.2" ry="8" transform="rotate(6 91 36)" fill="#9d98f8" stroke="#4742a8" strokeWidth="1.3" />
                {/* Eye & happy smile */}
                <circle cx="92" cy="46" r="2.6" fill="#ffffff" />
                <circle cx="93" cy="46" r="1.4" fill="#1e1b4b" />
                <circle cx="99.5" cy="50" r="1.7" fill="#312e81" />
              </svg>
            </div>

            {/* Bottom-right lush layered green tree */}
            <svg
              style={{ position: "absolute", bottom: 6, right: 6, width: 175, height: 122 }}
              viewBox="0 0 180 126"
              fill="none"
            >
              {/* Ground mound */}
              <path d="M12 126 C42 98, 138 96, 178 126 Z" fill="#d5c678" />
              <path d="M26 126 C56 105, 132 104, 168 126 Z" fill="#8bb947" />
              {/* Trunk & branches */}
              <path
                d="M106 112 C106 94, 102 78, 98 62 M103 82 L82 64 M104 78 L128 60 M96 70 L90 54"
                stroke="#8c5e35"
                strokeWidth="7"
                strokeLinecap="round"
              />
              <path
                d="M104 112 C104 94, 100 78, 97 64"
                stroke="#b07c4b"
                strokeWidth="2.5"
                strokeLinecap="round"
              />
              {/* Layered foliage canopies */}
              <circle cx="72" cy="56" r="20" fill="#2d9d34" />
              <circle cx="132" cy="54" r="21" fill="#2d9d34" />
              <circle cx="102" cy="36" r="26" fill="#3cb53f" />
              <circle cx="82" cy="44" r="19" fill="#4bc748" />
              <circle cx="122" cy="42" r="20" fill="#46bf45" />
              <circle cx="104" cy="28" r="16" fill="#63da59" />
              <circle cx="144" cy="64" r="14" fill="#38aa3b" />
              <circle cx="58" cy="66" r="13" fill="#3bb03e" />
              {/* Little shrubs & flowers at tree base */}
              <circle cx="54" cy="113" r="6" fill="#689f38" />
              <circle cx="62" cy="115" r="5" fill="#7cb342" />
              <circle cx="140" cy="112" r="7" fill="#689f38" />
              <circle cx="124" cy="116" r="2.2" fill="#ffca28" />
              <circle cx="86" cy="116" r="2.2" fill="#ef5350" />
            </svg>
          </>
        )}

        {theme === "forest" && (
          <svg
            style={{ position: "absolute", inset: 0, width: "100%", height: "100%" }}
            preserveAspectRatio="none"
            viewBox="0 0 1000 320"
            fill="none"
          >
            <path d="M0 245 Q220 175 470 235 T1000 215 L1000 320 L0 320 Z" fill="#9bd8a5" opacity="0.65" />
            <path d="M0 275 Q300 225 600 272 T1000 250 L1000 320 L0 320 Z" fill="#67b875" opacity="0.82" />
            {/* Pine silhouettes */}
            <polygon points="80,195 55,275 105,275" fill="#2e7d45" />
            <polygon points="122,215 102,280 142,280" fill="#3b9154" />
            <polygon points="900,190 872,272 928,272" fill="#2e7d45" />
            <polygon points="942,212 922,276 962,276" fill="#3b9154" />
          </svg>
        )}

        {theme === "ocean" && (
          <svg
            style={{ position: "absolute", inset: 0, width: "100%", height: "100%" }}
            preserveAspectRatio="none"
            viewBox="0 0 1000 320"
            fill="none"
          >
            <circle cx="850" cy="68" r="34" fill="#ffe57f" opacity="0.92" />
            <path d="M0 230 Q125 215 250 230 T500 230 T750 230 T1000 230 L1000 320 L0 320 Z" fill="#2a86b5" opacity="0.7" />
            <path d="M0 262 Q150 248 300 262 T600 262 T1000 262 L1000 320 L0 320 Z" fill="#1e6c96" opacity="0.85" />
            {/* Little sailboat */}
            <path d="M120 228 L168 228 L158 240 L130 240 Z" fill="#ffffff" />
            <polygon points="144,185 144,225 166,225" fill="#ff7043" />
            <polygon points="141,192 141,225 125,225" fill="#ffe082" />
          </svg>
        )}

        {theme === "night" && (
          <svg
            style={{ position: "absolute", inset: 0, width: "100%", height: "100%" }}
            viewBox="0 0 1000 320"
            fill="none"
            preserveAspectRatio="none"
          >
            {[
              [80, 42, 2], [160, 82, 1.5], [240, 36, 2.2], [350, 64, 1.4],
              [480, 32, 2], [610, 58, 1.6], [710, 40, 2.3], [790, 85, 1.5],
              [120, 130, 1.3], [910, 120, 1.8], [410, 110, 1.3], [660, 115, 1.4],
            ].map(([cx, cy, r], i) => (
              <circle key={i} cx={cx} cy={cy} r={r} fill="#fef08a" opacity="0.82" />
            ))}
            <path
              d="M875 38 A26 26 0 1 0 905 78 A20 20 0 1 1 875 38 Z"
              fill="#fde047"
            />
            <path d="M0 270 Q250 225 520 268 T1000 250 L1000 320 L0 320 Z" fill="#111827" opacity="0.85" />
          </svg>
        )}
      </div>

      {/* Horizontal Scrolling Typing Strip */}
      <div className="typing-strip-viewport">
        <div
          className="typing-strip-track"
          style={{ transform: `translateX(${offsetPx}px)` }}
        >
          {visibleChars}
        </div>
      </div>

      {/* Gentle prompt before user begins typing */}
      {!isStarted && !isPaused && cursorIndex === 0 && (
        <div className="typing-ready-hint">{t.readyPrompt}</div>
      )}

      {/* Pause Overlay */}
      {isPaused && (
        <div className="pause-overlay">
          <div className="pause-card">
            <h2>{t.pausedTitle}</h2>
            <p>{t.pausedSub}</p>
            <button type="button" className="primary-btn" onClick={onResume}>
              <Play size={16} fill="currentColor" />
              <span>{t.resume}</span>
            </button>
          </div>
        </div>
      )}

      {/* Bottom Progress Bar (Bright Yellow Track with Green Fill) */}
      <div className="canvas-progress-track">
        <div className="canvas-progress-fill" style={{ width: `${progressPercent}%` }} />
      </div>
    </div>
  );
};
