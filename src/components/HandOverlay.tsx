import React from "react";
import { FingerId } from "../types";
import { ActiveKeyTarget } from "../data/keyboardLayout";

interface HandOverlayProps {
  target: ActiveKeyTarget | null;
}

function getRowOffsetY(row: number): number {
  switch (row) {
    case 0:
      return -22; // Number row
    case 1:
      return -12; // Top row
    case 2:
      return 0; // Home row
    case 3:
      return 11; // Bottom row
    case 4:
      return 8; // Spacebar
    default:
      return 0;
  }
}

export const HandOverlay: React.FC<HandOverlayProps> = ({ target }) => {
  const activeFinger: FingerId | null =
    target && !target.isNumpad ? target.finger : null;
  const shiftFinger: FingerId | null =
    target && !target.isNumpad ? (target.shiftFinger ?? null) : null;

  const fingerStyle = (f: FingerId) => {
    const primary = activeFinger === f;
    const secondary = shiftFinger === f;
    if (primary) {
      return {
        fill: "rgba(34, 197, 94, 0.28)",
        stroke: "#22c55e",
        active: true,
      };
    }
    if (secondary) {
      return {
        fill: "rgba(245, 158, 11, 0.28)",
        stroke: "#f59e0b",
        active: true,
      };
    }
    return {
      fill: "rgba(155, 162, 172, 0.30)",
      stroke: "#3e444e",
      active: false,
    };
  };

  const fingerTranslate = (f: FingerId): string => {
    if (!target || target.isNumpad) return "translate(0, 0)";
    if (f === activeFinger) {
      const dy = getRowOffsetY(target.row);
      let dx = 0;
      // Index fingers reach inward for G/T/B/5 and H/Y/N/6
      if (f === "left-index" && target.colX > 5.4) dx = 22;
      if (f === "right-index" && target.colX < 7.6) dx = -22;
      return `translate(${dx}, ${dy})`;
    }
    if (f === shiftFinger) {
      return "translate(0, 10)";
    }
    return "translate(0, 0)";
  };

  // Exact home-row X centers in viewBox="0 0 900 236" (1 key unit = 60px):
  // A=135, S=195, D=255, F=315 | J=495, K=555, L=615, ;=675
  const renderFinger = (id: FingerId, d: string) => {
    const st = fingerStyle(id);
    const tr = fingerTranslate(id);
    return (
      <g
        key={id}
        transform={tr}
        style={{ transition: "transform 0.14s cubic-bezier(0.22, 0.85, 0.36, 1)" }}
      >
        <path
          d={d}
          fill={st.fill}
          stroke="#ffffff"
          strokeWidth={st.active ? 7 : 5.5}
          strokeLinecap="round"
          strokeLinejoin="round"
        />
        <path
          d={d}
          fill="none"
          stroke={st.stroke}
          strokeWidth={st.active ? 3.5 : 1.7}
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      </g>
    );
  };

  return (
    <svg
      className="hands-svg-overlay"
      viewBox="0 0 900 236"
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      {/* ===== LEFT HAND (A=135, S=195, D=255, F=315, Thumb on Space) ===== */}
      <g>
        {/* Palm & wrist base */}
        <path
          d="M160 242 L176 205 C160 195, 142 180, 136 166 L326 164 C342 178, 360 186, 382 184 L394 182 C404 181, 409 190, 402 198 L364 221 C348 229, 338 235, 334 242 Z"
          fill="rgba(155, 162, 172, 0.30)"
          stroke="#ffffff"
          strokeWidth="5.5"
          strokeLinejoin="round"
        />
        <path
          d="M160 242 L176 205 C160 195, 142 180, 136 166 M326 164 C342 178, 360 186, 382 184 L394 182 C404 181, 409 190, 402 198 L364 221 C348 229, 338 235, 334 242"
          fill="none"
          stroke="#3e444e"
          strokeWidth="1.7"
          strokeLinejoin="round"
        />

        {/* Left Pinky (A = 135) */}
        {renderFinger(
          "left-pinky",
          "M139 169 L118 124 C114 113, 122 103, 133 105 C141 106, 148 114, 152 124 L170 166"
        )}
        {/* Left Ring (S = 195) */}
        {renderFinger(
          "left-ring",
          "M180 166 L175 106 C174 94, 183 86, 194 86 C204 87, 211 95, 212 106 L216 164"
        )}
        {/* Left Middle (D = 255) */}
        {renderFinger(
          "left-middle",
          "M233 164 L234 96 C234 84, 243 76, 254 76 C265 76, 273 85, 273 96 L271 164"
        )}
        {/* Left Index (F = 315) */}
        {renderFinger(
          "left-index",
          "M288 165 L296 106 C297 94, 307 87, 317 88 C327 90, 334 99, 332 111 L324 167"
        )}
        {/* Left Thumb (Space) */}
        {renderFinger(
          "left-thumb",
          "M338 186 L382 176 C396 173, 408 180, 409 190 C410 199, 401 207, 388 211 L348 222"
        )}
      </g>

      {/* ===== RIGHT HAND (J=495, K=555, L=615, ;=675, Thumb on Space) ===== */}
      <g>
        {/* Palm & wrist base */}
        <path
          d="M652 242 L636 205 C652 195, 670 180, 676 166 L486 164 C470 178, 452 186, 430 184 L418 182 C408 181, 403 190, 410 198 L448 221 C464 229, 474 235, 478 242 Z"
          fill="rgba(155, 162, 172, 0.30)"
          stroke="#ffffff"
          strokeWidth="5.5"
          strokeLinejoin="round"
        />
        <path
          d="M652 242 L636 205 C652 195, 670 180, 676 166 M486 164 C470 178, 452 186, 430 184 L418 182 C408 181, 403 190, 410 198 L448 221 C464 229, 474 235, 478 242"
          fill="none"
          stroke="#3e444e"
          strokeWidth="1.7"
          strokeLinejoin="round"
        />

        {/* Right Thumb (Space) */}
        {renderFinger(
          "right-thumb",
          "M474 186 L430 176 C416 173, 404 180, 403 190 C402 199, 411 207, 424 211 L464 222"
        )}
        {/* Right Index (J = 495) */}
        {renderFinger(
          "right-index",
          "M524 165 L516 106 C515 94, 505 87, 495 88 C485 90, 478 99, 480 111 L488 167"
        )}
        {/* Right Middle (K = 555) */}
        {renderFinger(
          "right-middle",
          "M579 164 L578 96 C578 84, 569 76, 558 76 C547 76, 539 85, 539 96 L541 164"
        )}
        {/* Right Ring (L = 615) */}
        {renderFinger(
          "right-ring",
          "M632 166 L637 106 C638 94, 629 86, 618 86 C608 87, 601 95, 600 106 L596 164"
        )}
        {/* Right Pinky (; = 675) */}
        {renderFinger(
          "right-pinky",
          "M673 169 L694 124 C698 113, 690 103, 679 105 C671 106, 664 114, 660 124 L642 166"
        )}
      </g>
    </svg>
  );
};
