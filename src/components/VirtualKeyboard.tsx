import React from "react";
import {
  ActiveKeyTarget,
  FINGER_ZONE_COLORS,
  MAIN_KEYBOARD_ROWS,
  NUMPAD_KEYS,
} from "../data/keyboardLayout";
import { HandOverlay } from "./HandOverlay";

interface VirtualKeyboardProps {
  target: ActiveKeyTarget | null;
  pressedKeyId: string | null;
  pressedErrorKeyId: string | null;
  showHands: boolean;
}

export const VirtualKeyboard: React.FC<VirtualKeyboardProps> = ({
  target,
  pressedKeyId,
  pressedErrorKeyId,
  showHands,
}) => {
  const isTarget = (id: string) => {
    if (!target) return false;
    return target.keyId === id || target.shiftKeyId === id;
  };

  return (
    <div className="keyboard-dock">
      <div className="keyboard-board">
        {/* Left Main ANSI 15-unit Block */}
        <div className="keyboard-main-block">
          {MAIN_KEYBOARD_ROWS.map((row, rowIndex) => (
            <div className="keyboard-row" key={rowIndex}>
              {row.map((key) => {
                const colors = FINGER_ZONE_COLORS[key.finger];
                const active = isTarget(key.id);
                const pressedOk = pressedKeyId === key.id;
                const pressedErr = pressedErrorKeyId === key.id;
                const isSmallLabel = key.label.length > 2;

                const style: React.CSSProperties = {
                  flex: key.width,
                  backgroundColor: active ? colors.activeBg : colors.bg,
                  borderColor: colors.border,
                  color: active ? colors.activeText : "#1a1a1a",
                };

                return (
                  <div
                    key={key.id}
                    className={`keycap ${active ? "target-active" : ""} ${
                      pressedOk ? "pressed-ok" : ""
                    } ${pressedErr ? "pressed-err" : ""}`}
                    style={style}
                  >
                    {key.shiftLabel ? (
                      <>
                        <span className="keycap-shift">{key.shiftLabel}</span>
                        <span className="keycap-label">{key.label}</span>
                      </>
                    ) : (
                      <span className={`keycap-label ${isSmallLabel ? "small" : ""}`}>
                        {key.label}
                      </span>
                    )}
                    {key.homeBump && <span className="keycap-bump" />}
                  </div>
                );
              })}
            </div>
          ))}

          {/* Translucent Outlined Hands Overlay */}
          {showHands && <HandOverlay target={target} />}
        </div>

        {/* Spacer between Main Keyboard & Numpad */}
        <div />

        {/* Right Numpad Block (exact RapidTyping 5.5 4x5 layout) */}
        <div className="keyboard-numpad">
          {NUMPAD_KEYS.map((nk) => {
            const colors = FINGER_ZONE_COLORS[nk.finger];
            const active = isTarget(nk.id);
            const pressedOk = pressedKeyId === nk.id;
            const pressedErr = pressedErrorKeyId === nk.id;

            const style: React.CSSProperties = {
              gridColumn: nk.gridCol,
              gridRow: nk.gridRow,
              backgroundColor: active ? colors.activeBg : colors.bg,
              borderColor: colors.border,
              color: active ? colors.activeText : "#1a1a1a",
            };

            return (
              <div
                key={nk.id}
                className={`keycap ${active ? "target-active" : ""} ${
                  pressedOk ? "pressed-ok" : ""
                } ${pressedErr ? "pressed-err" : ""}`}
                style={style}
              >
                <span
                  className={`keycap-label ${nk.label.length > 2 ? "small" : ""}`}
                  style={{ whiteSpace: "pre-line" }}
                >
                  {nk.label}
                </span>
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
};
