import React from "react";
import { RotateCcw, ArrowRight, BarChart3, Star, Trophy } from "lucide-react";
import { LanguageCode, LessonResult } from "../types";
import { UI_STRINGS } from "../data/i18n";

interface ResultModalProps {
  result: LessonResult;
  hasNextLesson: boolean;
  language: LanguageCode;
  onTryAgain: () => void;
  onNextLesson: () => void;
  onViewStats: () => void;
}

export const ResultModal: React.FC<ResultModalProps> = ({
  result,
  hasNextLesson,
  language,
  onTryAgain,
  onNextLesson,
  onViewStats,
}) => {
  const t = UI_STRINGS[language];

  const ratingLabel =
    result.rating === "excellent"
      ? t.resultExcellent
      : result.rating === "good"
      ? t.resultGood
      : result.rating === "ok"
      ? t.resultOk
      : t.resultTryAgain;

  const starCount =
    result.rating === "excellent"
      ? 3
      : result.rating === "good"
      ? 2
      : result.rating === "ok"
      ? 1
      : 0;

  const speedPct = Math.min(100, Math.round((result.wpm / 60) * 100));
  const accPct = Math.min(100, Math.round(result.accuracy));
  const slowPct = Math.min(100, Math.round(result.slowdownPercent));

  const weakKeys = Object.entries(result.keyStats)
    .filter(([, s]) => s.errors > 0)
    .sort((a, b) => b[1].errors - a[1].errors)
    .slice(0, 6);

  return (
    <div className="modal-backdrop" role="dialog" aria-modal="true">
      <div className="result-modal">
        <div className={`result-banner ${result.rating}`}>
          <div>
            <div style={{ fontSize: 12.5, opacity: 0.9, marginBottom: 4 }}>
              {result.courseTitle} — {result.lessonTitle}
            </div>
            <h2 style={{ margin: 0, fontSize: 24, display: "flex", alignItems: "center", gap: 8 }}>
              <Trophy size={22} />
              {ratingLabel}
            </h2>
          </div>

          <div style={{ display: "flex", gap: 4 }}>
            {[1, 2, 3].map((idx) => (
              <Star
                key={idx}
                size={24}
                fill={idx <= starCount ? "#fde047" : "rgba(255,255,255,0.25)"}
                color={idx <= starCount ? "#facc15" : "rgba(255,255,255,0.5)"}
              />
            ))}
          </div>
        </div>

        <div className="result-body">
          {/* Speed bar */}
          <div className="metric-bar-row">
            <div className="metric-bar-head">
              <span>{t.speed}</span>
              <span>
                {result.wpm} WPM ({result.cpm} CPM)
              </span>
            </div>
            <div className="metric-bar-track">
              <div
                className="metric-bar-fill"
                style={{
                  width: `${Math.max(8, speedPct)}%`,
                  background: "linear-gradient(90deg, #22c55e, #4ade80)",
                }}
              />
            </div>
          </div>

          {/* Accuracy bar */}
          <div className="metric-bar-row">
            <div className="metric-bar-head">
              <span>{t.accuracy}</span>
              <span>
                {result.accuracy}% ({result.correctChars}/{result.totalChars}, {t.errors}: {result.errorCount})
              </span>
            </div>
            <div className="metric-bar-track">
              <div
                className="metric-bar-fill"
                style={{
                  width: `${accPct}%`,
                  background:
                    accPct >= 95
                      ? "linear-gradient(90deg, #2563eb, #38bdf8)"
                      : accPct >= 88
                      ? "linear-gradient(90deg, #f59e0b, #fbbf24)"
                      : "linear-gradient(90deg, #dc2626, #f87171)",
                }}
              />
            </div>
          </div>

          {/* Slowdown bar */}
          <div className="metric-bar-row">
            <div className="metric-bar-head">
              <span>{t.slowdown}</span>
              <span>{result.slowdownPercent}%</span>
            </div>
            <div className="metric-bar-track">
              <div
                className="metric-bar-fill"
                style={{
                  width: `${Math.max(4, slowPct)}%`,
                  background:
                    slowPct <= 15
                      ? "#4ade80"
                      : slowPct <= 35
                      ? "#f59e0b"
                      : "#ef4444",
                }}
              />
            </div>
          </div>

          {/* Weak keys section */}
          <div
            style={{
              background: "#f8fafc",
              border: "1px solid #e2e8f0",
              borderRadius: 8,
              padding: "10px 12px",
            }}
          >
            <div style={{ fontSize: 12, fontWeight: 700, color: "#475569", marginBottom: 8 }}>
              {t.weakKeys}
            </div>
            {weakKeys.length === 0 ? (
              <div style={{ fontSize: 13, color: "#15803d", fontWeight: 600 }}>
                {t.allKeysGreat}
              </div>
            ) : (
              <div style={{ display: "flex", flexWrap: "wrap", gap: 6 }}>
                {weakKeys.map(([ch, stat]) => (
                  <span
                    key={ch}
                    style={{
                      display: "inline-flex",
                      alignItems: "center",
                      gap: 5,
                      padding: "3px 9px",
                      borderRadius: 6,
                      background: "#fee2e2",
                      border: "1px solid #fca5a5",
                      color: "#991b1b",
                      fontSize: 12.5,
                      fontWeight: 700,
                      fontFamily: "Consolas, monospace",
                    }}
                  >
                    <span>{ch === " " ? "Space" : ch}</span>
                    <span style={{ fontWeight: 500, fontSize: 11 }}>×{stat.errors}</span>
                  </span>
                ))}
              </div>
            )}
          </div>
        </div>

        <div className="result-actions">
          <button type="button" className="secondary-btn" onClick={onViewStats}>
            <BarChart3 size={16} />
            <span>{t.viewStats}</span>
          </button>

          <button type="button" className="secondary-btn" onClick={onTryAgain}>
            <RotateCcw size={16} />
            <span>{t.tryAgain}</span>
          </button>

          {hasNextLesson && (
            <button type="button" className="primary-btn" onClick={onNextLesson}>
              <span>{t.nextLesson}</span>
              <ArrowRight size={16} />
            </button>
          )}
        </div>
      </div>
    </div>
  );
};
