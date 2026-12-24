import React from "react";
import { Trash2, TrendingUp } from "lucide-react";
import { LanguageCode, LessonResult } from "../types";
import { UI_STRINGS } from "../data/i18n";

interface StatisticsViewProps {
  studentName: string;
  results: LessonResult[];
  language: LanguageCode;
  onClearHistory: () => void;
}

const HEATMAP_ROWS = [
  ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "="],
  ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p", "[", "]"],
  ["a", "s", "d", "f", "g", "h", "j", "k", "l", ";", "'"],
  ["z", "x", "c", "v", "b", "n", "m", ",", ".", "/"],
];

function formatDuration(totalSec: number): string {
  const m = Math.floor(totalSec / 60);
  const s = Math.round(totalSec % 60);
  if (m === 0) return `${s}d`;
  return `${m}m ${s}d`;
}

export const StatisticsView: React.FC<StatisticsViewProps> = ({
  studentName,
  results,
  language,
  onClearHistory,
}) => {
  const t = UI_STRINGS[language];
  const [chartMode, setChartMode] = React.useState<"wpm" | "accuracy">("wpm");

  const sortedAsc = React.useMemo(
    () => [...results].sort((a, b) => a.timestamp - b.timestamp),
    [results]
  );
  const sortedDesc = React.useMemo(() => [...sortedAsc].reverse(), [sortedAsc]);

  const summary = React.useMemo(() => {
    if (results.length === 0) {
      return { avgWpm: 0, bestWpm: 0, avgAcc: 0, totalSec: 0, count: 0 };
    }
    const avgWpm = Math.round(results.reduce((s, r) => s + r.wpm, 0) / results.length);
    const bestWpm = Math.max(...results.map((r) => r.wpm));
    const avgAcc = Math.round(results.reduce((s, r) => s + r.accuracy, 0) / results.length);
    const totalSec = results.reduce((s, r) => s + r.durationSec, 0);
    return { avgWpm, bestWpm, avgAcc, totalSec, count: results.length };
  }, [results]);

  // Aggregate per-key hits & errors across all sessions
  const keyAggregate = React.useMemo(() => {
    const agg: Record<string, { hits: number; errors: number }> = {};
    for (const r of results) {
      for (const [k, stat] of Object.entries(r.keyStats || {})) {
        const lower = k.toLowerCase();
        if (!agg[lower]) agg[lower] = { hits: 0, errors: 0 };
        agg[lower].hits += stat.hits;
        agg[lower].errors += stat.errors;
      }
    }
    return agg;
  }, [results]);

  // SVG chart data (last 20 sessions)
  const chartSessions = sortedAsc.slice(-20);
  const maxVal =
    chartMode === "accuracy"
      ? 100
      : Math.max(40, ...chartSessions.map((r) => r.wpm), 10);

  const chartPoints = chartSessions.map((r, i) => {
    const x =
      chartSessions.length === 1
        ? 240
        : 36 + (i / (chartSessions.length - 1)) * 414;
    const val = chartMode === "accuracy" ? r.accuracy : r.wpm;
    const y = 165 - (val / maxVal) * 135;
    return { x, y, val, label: r.lessonTitle };
  });

  const polylineStr = chartPoints.map((p) => `${p.x},${p.y}`).join(" ");

  return (
    <div className="page-view">
      <div className="page-header">
        <div>
          <h1>
            {t.statsTitle} — {studentName}
          </h1>
        </div>
        {results.length > 0 && (
          <button
            type="button"
            className="secondary-btn"
            style={{ color: "#cf222e", borderColor: "#f3c6c6" }}
            onClick={() => {
              if (window.confirm(t.confirmClear)) {
                onClearHistory();
              }
            }}
          >
            <Trash2 size={15} />
            <span>{t.clearHistory}</span>
          </button>
        )}
      </div>

      <div className="stats-body">
        {/* KPI Cards */}
        <div className="kpi-grid">
          <div className="kpi-card">
            <div className="kpi-label">{t.avgWpm}</div>
            <div className="kpi-value" style={{ color: "#15803d" }}>
              {summary.avgWpm}
            </div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">{t.bestWpm}</div>
            <div className="kpi-value" style={{ color: "#1d4ed8" }}>
              {summary.bestWpm}
            </div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">{t.avgAccuracy}</div>
            <div className="kpi-value" style={{ color: "#b45309" }}>
              {summary.avgAcc}%
            </div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">{t.totalTime}</div>
            <div className="kpi-value">{formatDuration(summary.totalSec)}</div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">{t.lessonsDone}</div>
            <div className="kpi-value">{summary.count}</div>
          </div>
        </div>

        {results.length === 0 ? (
          <div
            className="panel-card"
            style={{
              textAlign: "center",
              padding: "48px 24px",
              color: "#64748b",
              display: "flex",
              flexDirection: "column",
              alignItems: "center",
              gap: 10,
            }}
          >
            <TrendingUp size={40} color="#94a3b8" />
            <div style={{ fontSize: 15, fontWeight: 600 }}>{t.noStatsYet}</div>
          </div>
        ) : (
          <>
            <div className="stats-panels">
              {/* Progress Line Chart */}
              <div className="panel-card">
                <h3>
                  <span>{t.progressChart}</span>
                  <div style={{ display: "flex", gap: 6 }}>
                    <button
                      type="button"
                      className="secondary-btn"
                      style={{
                        padding: "4px 10px",
                        fontSize: 12,
                        background: chartMode === "wpm" ? "#e0f2fe" : "#fff",
                        borderColor: chartMode === "wpm" ? "#38bdf8" : "#d0d7de",
                      }}
                      onClick={() => setChartMode("wpm")}
                    >
                      WPM
                    </button>
                    <button
                      type="button"
                      className="secondary-btn"
                      style={{
                        padding: "4px 10px",
                        fontSize: 12,
                        background: chartMode === "accuracy" ? "#dcfce7" : "#fff",
                        borderColor: chartMode === "accuracy" ? "#4ade80" : "#d0d7de",
                      }}
                      onClick={() => setChartMode("accuracy")}
                    >
                      {t.accuracy} %
                    </button>
                  </div>
                </h3>

                <svg width="100%" viewBox="0 0 470 190" style={{ display: "block" }}>
                  {/* Horizontal Grid */}
                  {[0, 0.25, 0.5, 0.75, 1].map((ratio, idx) => {
                    const y = 165 - ratio * 135;
                    const labelVal = Math.round(ratio * maxVal);
                    return (
                      <g key={idx}>
                        <line x1="36" y1={y} x2="454" y2={y} stroke="#e5e7eb" strokeDasharray="3 3" />
                        <text x="28" y={y + 4} textAnchor="end" fontSize="10" fill="#6b7280">
                          {labelVal}
                        </text>
                      </g>
                    );
                  })}

                  {/* Line */}
                  {chartPoints.length > 1 && (
                    <polyline
                      fill="none"
                      stroke={chartMode === "wpm" ? "#2563eb" : "#16a34a"}
                      strokeWidth="2.8"
                      strokeLinejoin="round"
                      strokeLinecap="round"
                      points={polylineStr}
                    />
                  )}

                  {/* Data Points */}
                  {chartPoints.map((p, i) => (
                    <g key={i}>
                      <circle
                        cx={p.x}
                        cy={p.y}
                        r="4.5"
                        fill="#ffffff"
                        stroke={chartMode === "wpm" ? "#2563eb" : "#16a34a"}
                        strokeWidth="2.5"
                      >
                        <title>
                          {p.label}: {p.val} {chartMode === "wpm" ? "WPM" : "%"}
                        </title>
                      </circle>
                    </g>
                  ))}
                </svg>
              </div>

              {/* Per-Key Accuracy Heatmap */}
              <div className="panel-card">
                <h3>{t.keyHeatmap}</h3>
                <div style={{ display: "flex", flexDirection: "column", gap: 5 }}>
                  {HEATMAP_ROWS.map((row, rIdx) => (
                    <div
                      key={rIdx}
                      style={{
                        display: "flex",
                        gap: 4,
                        paddingLeft: rIdx * 10,
                      }}
                    >
                      {row.map((ch) => {
                        const stat = keyAggregate[ch];
                        let bg = "#eef1f5";
                        let color = "#64748b";
                        let title = `${ch.toUpperCase()}: -`;
                        if (stat && stat.hits + stat.errors > 0) {
                          const total = stat.hits + stat.errors;
                          const acc = Math.round((stat.hits / total) * 100);
                          title = `${ch.toUpperCase()}: ${acc}% (${stat.hits} ok, ${stat.errors} err)`;
                          if (acc >= 95) {
                            bg = "#86efac";
                            color = "#14532d";
                          } else if (acc >= 85) {
                            bg = "#fde047";
                            color = "#713f12";
                          } else {
                            bg = "#fca5a5";
                            color = "#7f1d1d";
                          }
                        }
                        return (
                          <div
                            key={ch}
                            title={title}
                            style={{
                              width: 30,
                              height: 30,
                              borderRadius: 4,
                              background: bg,
                              color,
                              display: "flex",
                              alignItems: "center",
                              justifyContent: "center",
                              fontSize: 12,
                              fontWeight: 700,
                              border: "1px solid rgba(0,0,0,0.08)",
                            }}
                          >
                            {ch.toUpperCase()}
                          </div>
                        );
                      })}
                    </div>
                  ))}
                  <div style={{ display: "flex", gap: 12, marginTop: 8, fontSize: 11.5, color: "#555" }}>
                    <span>
                      <strong style={{ color: "#15803d" }}>■</strong> ≥95%
                    </span>
                    <span>
                      <strong style={{ color: "#a16207" }}>■</strong> 85–94%
                    </span>
                    <span>
                      <strong style={{ color: "#b91c1c" }}>■</strong> &lt;85%
                    </span>
                    <span>
                      <strong style={{ color: "#94a3b8" }}>■</strong> Belum dilatih
                    </span>
                  </div>
                </div>
              </div>
            </div>

            {/* Session History Table */}
            <div className="panel-card">
              <h3>{t.sessionHistory}</h3>
              <div style={{ overflowX: "auto" }}>
                <table className="history-table">
                  <thead>
                    <tr>
                      <th>{t.dateCol}</th>
                      <th>{t.lessonCol}</th>
                      <th>WPM</th>
                      <th>CPM</th>
                      <th>{t.accuracy}</th>
                      <th>{t.errors}</th>
                      <th>{t.ratingCol}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {sortedDesc.map((r) => (
                      <tr key={r.id}>
                        <td>
                          {new Date(r.timestamp).toLocaleString(
                            language === "id" ? "id-ID" : "en-US",
                            {
                              day: "2-digit",
                              month: "short",
                              hour: "2-digit",
                              minute: "2-digit",
                            }
                          )}
                        </td>
                        <td>
                          <strong>{r.lessonTitle}</strong>
                          <div style={{ fontSize: 11, color: "#64748b" }}>{r.courseTitle}</div>
                        </td>
                        <td>
                          <strong>{r.wpm}</strong>
                        </td>
                        <td>{r.cpm}</td>
                        <td>{r.accuracy}%</td>
                        <td>{r.errorCount}</td>
                        <td>
                          <span className={`rating-pill ${r.rating}`}>
                            {r.rating === "excellent"
                              ? t.resultExcellent
                              : r.rating === "good"
                              ? t.resultGood
                              : r.rating === "ok"
                              ? t.resultOk
                              : t.resultTryAgain}
                          </span>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>
          </>
        )}
      </div>
    </div>
  );
};
