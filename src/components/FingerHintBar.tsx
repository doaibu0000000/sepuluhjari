import React from "react";
import { Volume2, VolumeX, Hand, Keyboard } from "lucide-react";
import { LanguageCode } from "../types";
import { ActiveKeyTarget, FINGER_ZONE_COLORS } from "../data/keyboardLayout";
import { FINGER_NAMES, UI_STRINGS } from "../data/i18n";

interface FingerHintBarProps {
  target: ActiveKeyTarget | null;
  language: LanguageCode;
  soundEnabled: boolean;
  showHands: boolean;
  showKeyboard: boolean;
  onToggleSound: () => void;
  onToggleHands: () => void;
  onToggleKeyboard: () => void;
}

export const FingerHintBar: React.FC<FingerHintBarProps> = ({
  target,
  language,
  soundEnabled,
  showHands,
  showKeyboard,
  onToggleSound,
  onToggleHands,
  onToggleKeyboard,
}) => {
  const t = UI_STRINGS[language];
  const zoneColor = target ? FINGER_ZONE_COLORS[target.finger] : null;
  const fingerText = target ? FINGER_NAMES[language][target.finger] : "";

  return (
    <div className="finger-hint-bar">
      <div className="finger-hint-left">
        {target && zoneColor ? (
          <>
            <span
              className="finger-key-badge"
              style={{
                backgroundColor: zoneColor.badgeBg,
                color: target.finger.includes("middle") ? "#ffffff" : "#151515",
              }}
            >
              {target.displayChar}
            </span>
            <span className="finger-hint-text">{fingerText}</span>
            {target.requiresShift && (
              <span className="finger-hint-shift">
                {target.shiftKeyId === "ShiftRight" ? t.withShiftRight : t.withShiftLeft}
              </span>
            )}
          </>
        ) : (
          <span className="finger-hint-text" style={{ color: "#6b7280" }}>
            Sepuluh Jari
          </span>
        )}
      </div>

      <div className="finger-hint-controls">
        <button
          type="button"
          className={`hint-toggle-btn ${showHands ? "active" : ""}`}
          onClick={onToggleHands}
          title={t.toggleHands}
        >
          <Hand size={17} />
        </button>

        <button
          type="button"
          className={`hint-toggle-btn ${showKeyboard ? "active" : ""}`}
          onClick={onToggleKeyboard}
          title={t.toggleKeyboard}
        >
          <Keyboard size={17} />
        </button>

        <button
          type="button"
          className="hint-toggle-btn"
          onClick={onToggleSound}
          title={soundEnabled ? t.soundOn : t.soundOff}
          style={{ color: soundEnabled ? "#666b73" : "#d32f2f" }}
        >
          {soundEnabled ? <Volume2 size={20} /> : <VolumeX size={20} />}
        </button>
      </div>
    </div>
  );
};
