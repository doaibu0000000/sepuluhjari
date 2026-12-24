import { FingerId } from "../types";

export interface KeyDef {
  id: string; // e.g., "KeyF", "Space", "ShiftLeft", "Numpad7"
  label: string; // Primary displayed text (bottom/center)
  shiftLabel?: string; // Top symbol for dual keys
  char?: string; // Normal character produced
  shiftChar?: string; // Shifted character produced
  width: number; // In keyboard units (standard key = 1)
  finger: FingerId;
  homeBump?: boolean;
  row: number; // 0 = number, 1 = top, 2 = home, 3 = bottom, 4 = space
  colX?: number; // Computed center X in units (0..15 for main block)
}

export interface NumpadKeyDef {
  id: string;
  label: string;
  char?: string;
  finger: FingerId;
  gridCol: string;
  gridRow: string;
  tall?: boolean;
  wide?: boolean;
}

export const FINGER_ZONE_COLORS: Record<
  FingerId,
  { bg: string; border: string; activeBg: string; activeText: string; badgeBg: string; ring: string }
> = {
  "left-pinky": {
    bg: "#f2942c",
    border: "#c97014",
    activeBg: "#7b4312",
    activeText: "#ffffff",
    badgeBg: "#f2942c",
    ring: "#f2942c",
  },
  "left-ring": {
    bg: "#f5df26",
    border: "#c4b00e",
    activeBg: "#8a7a00",
    activeText: "#ffffff",
    badgeBg: "#f5df26",
    ring: "#e6c900",
  },
  "left-middle": {
    bg: "#2693f2",
    border: "#156ec0",
    activeBg: "#0d4785",
    activeText: "#ffffff",
    badgeBg: "#2693f2",
    ring: "#2693f2",
  },
  "left-index": {
    bg: "#f4852c",
    border: "#c66315",
    activeBg: "#74441f",
    activeText: "#ffffff",
    badgeBg: "#f4852c",
    ring: "#f4852c",
  },
  "right-index": {
    bg: "#7ad64b",
    border: "#56a82d",
    activeBg: "#2d6d12",
    activeText: "#ffffff",
    badgeBg: "#7ad64b",
    ring: "#5bc429",
  },
  "right-middle": {
    bg: "#2693f2",
    border: "#156ec0",
    activeBg: "#0d4785",
    activeText: "#ffffff",
    badgeBg: "#2693f2",
    ring: "#2693f2",
  },
  "right-ring": {
    bg: "#f5df26",
    border: "#c4b00e",
    activeBg: "#8a7a00",
    activeText: "#ffffff",
    badgeBg: "#f5df26",
    ring: "#e6c900",
  },
  "right-pinky": {
    bg: "#f2942c",
    border: "#c97014",
    activeBg: "#7b4312",
    activeText: "#ffffff",
    badgeBg: "#f2942c",
    ring: "#f2942c",
  },
  "left-thumb": {
    bg: "#b6b8bc",
    border: "#898b90",
    activeBg: "#52555b",
    activeText: "#ffffff",
    badgeBg: "#b6b8bc",
    ring: "#8c8f96",
  },
  "right-thumb": {
    bg: "#b6b8bc",
    border: "#898b90",
    activeBg: "#52555b",
    activeText: "#ffffff",
    badgeBg: "#b6b8bc",
    ring: "#8c8f96",
  },
};

export const MAIN_KEYBOARD_ROWS: KeyDef[][] = [
  // Row 0: Number row (sum = 15)
  [
    { id: "Backquote", label: "`", shiftLabel: "~", char: "`", shiftChar: "~", width: 1, finger: "left-pinky", row: 0 },
    { id: "Digit1", label: "1", shiftLabel: "!", char: "1", shiftChar: "!", width: 1, finger: "left-pinky", row: 0 },
    { id: "Digit2", label: "2", shiftLabel: "@", char: "2", shiftChar: "@", width: 1, finger: "left-ring", row: 0 },
    { id: "Digit3", label: "3", shiftLabel: "#", char: "3", shiftChar: "#", width: 1, finger: "left-middle", row: 0 },
    { id: "Digit4", label: "4", shiftLabel: "$", char: "4", shiftChar: "$", width: 1, finger: "left-index", row: 0 },
    { id: "Digit5", label: "5", shiftLabel: "%", char: "5", shiftChar: "%", width: 1, finger: "left-index", row: 0 },
    { id: "Digit6", label: "6", shiftLabel: "^", char: "6", shiftChar: "^", width: 1, finger: "right-index", row: 0 },
    { id: "Digit7", label: "7", shiftLabel: "&", char: "7", shiftChar: "&", width: 1, finger: "right-index", row: 0 },
    { id: "Digit8", label: "8", shiftLabel: "*", char: "8", shiftChar: "*", width: 1, finger: "right-middle", row: 0 },
    { id: "Digit9", label: "9", shiftLabel: "(", char: "9", shiftChar: "(", width: 1, finger: "right-ring", row: 0 },
    { id: "Digit0", label: "0", shiftLabel: ")", char: "0", shiftChar: ")", width: 1, finger: "right-pinky", row: 0 },
    { id: "Minus", label: "-", shiftLabel: "_", char: "-", shiftChar: "_", width: 1, finger: "right-pinky", row: 0 },
    { id: "Equal", label: "=", shiftLabel: "+", char: "=", shiftChar: "+", width: 1, finger: "right-pinky", row: 0 },
    { id: "Backspace", label: "Back Space", width: 2, finger: "right-pinky", row: 0 },
  ],
  // Row 1: Top alpha row (sum = 15)
  [
    { id: "Tab", label: "Tab", char: "\t", width: 1.5, finger: "left-pinky", row: 1 },
    { id: "KeyQ", label: "Q", char: "q", shiftChar: "Q", width: 1, finger: "left-pinky", row: 1 },
    { id: "KeyW", label: "W", char: "w", shiftChar: "W", width: 1, finger: "left-ring", row: 1 },
    { id: "KeyE", label: "E", char: "e", shiftChar: "E", width: 1, finger: "left-middle", row: 1 },
    { id: "KeyR", label: "R", char: "r", shiftChar: "R", width: 1, finger: "left-index", row: 1 },
    { id: "KeyT", label: "T", char: "t", shiftChar: "T", width: 1, finger: "left-index", row: 1 },
    { id: "KeyY", label: "Y", char: "y", shiftChar: "Y", width: 1, finger: "right-index", row: 1 },
    { id: "KeyU", label: "U", char: "u", shiftChar: "U", width: 1, finger: "right-index", row: 1 },
    { id: "KeyI", label: "I", char: "i", shiftChar: "I", width: 1, finger: "right-middle", row: 1 },
    { id: "KeyO", label: "O", char: "o", shiftChar: "O", width: 1, finger: "right-ring", row: 1 },
    { id: "KeyP", label: "P", char: "p", shiftChar: "P", width: 1, finger: "right-pinky", row: 1 },
    { id: "BracketLeft", label: "[", shiftLabel: "{", char: "[", shiftChar: "{", width: 1, finger: "right-pinky", row: 1 },
    { id: "BracketRight", label: "]", shiftLabel: "}", char: "]", shiftChar: "}", width: 1, finger: "right-pinky", row: 1 },
    { id: "Backslash", label: "\\", shiftLabel: "|", char: "\\", shiftChar: "|", width: 1.5, finger: "right-pinky", row: 1 },
  ],
  // Row 2: Home row (sum = 15)
  [
    { id: "CapsLock", label: "Caps Lock", width: 1.75, finger: "left-pinky", row: 2 },
    { id: "KeyA", label: "A", char: "a", shiftChar: "A", width: 1, finger: "left-pinky", row: 2 },
    { id: "KeyS", label: "S", char: "s", shiftChar: "S", width: 1, finger: "left-ring", row: 2 },
    { id: "KeyD", label: "D", char: "d", shiftChar: "D", width: 1, finger: "left-middle", row: 2 },
    { id: "KeyF", label: "F", char: "f", shiftChar: "F", width: 1, finger: "left-index", homeBump: true, row: 2 },
    { id: "KeyG", label: "G", char: "g", shiftChar: "G", width: 1, finger: "left-index", row: 2 },
    { id: "KeyH", label: "H", char: "h", shiftChar: "H", width: 1, finger: "right-index", row: 2 },
    { id: "KeyJ", label: "J", char: "j", shiftChar: "J", width: 1, finger: "right-index", homeBump: true, row: 2 },
    { id: "KeyK", label: "K", char: "k", shiftChar: "K", width: 1, finger: "right-middle", row: 2 },
    { id: "KeyL", label: "L", char: "l", shiftChar: "L", width: 1, finger: "right-ring", row: 2 },
    { id: "Semicolon", label: ";", shiftLabel: ":", char: ";", shiftChar: ":", width: 1, finger: "right-pinky", row: 2 },
    { id: "Quote", label: "'", shiftLabel: '"', char: "'", shiftChar: '"', width: 1, finger: "right-pinky", row: 2 },
    { id: "Enter", label: "Enter", char: "\n", width: 2.25, finger: "right-pinky", row: 2 },
  ],
  // Row 3: Bottom alpha row (sum = 15)
  [
    { id: "ShiftLeft", label: "Shift", width: 2.25, finger: "left-pinky", row: 3 },
    { id: "KeyZ", label: "Z", char: "z", shiftChar: "Z", width: 1, finger: "left-pinky", row: 3 },
    { id: "KeyX", label: "X", char: "x", shiftChar: "X", width: 1, finger: "left-ring", row: 3 },
    { id: "KeyC", label: "C", char: "c", shiftChar: "C", width: 1, finger: "left-middle", row: 3 },
    { id: "KeyV", label: "V", char: "v", shiftChar: "V", width: 1, finger: "left-index", row: 3 },
    { id: "KeyB", label: "B", char: "b", shiftChar: "B", width: 1, finger: "left-index", row: 3 },
    { id: "KeyN", label: "N", char: "n", shiftChar: "N", width: 1, finger: "right-index", row: 3 },
    { id: "KeyM", label: "M", char: "m", shiftChar: "M", width: 1, finger: "right-index", row: 3 },
    { id: "Comma", label: ",", shiftLabel: "<", char: ",", shiftChar: "<", width: 1, finger: "right-middle", row: 3 },
    { id: "Period", label: ".", shiftLabel: ">", char: ".", shiftChar: ">", width: 1, finger: "right-ring", row: 3 },
    { id: "Slash", label: "/", shiftLabel: "?", char: "/", shiftChar: "?", width: 1, finger: "right-pinky", row: 3 },
    { id: "ShiftRight", label: "Shift", width: 2.75, finger: "right-pinky", row: 3 },
  ],
  // Row 4: Modifier & Spacebar row (sum = 15)
  [
    { id: "ControlLeft", label: "Ctrl", width: 1.25, finger: "left-pinky", row: 4 },
    { id: "MetaLeft", label: "Win", width: 1.25, finger: "left-pinky", row: 4 },
    { id: "AltLeft", label: "Alt", width: 1.25, finger: "left-middle", row: 4 },
    { id: "Space", label: "", char: " ", width: 6.25, finger: "right-thumb", row: 4 },
    { id: "AltRight", label: "AltGr", width: 1.25, finger: "right-ring", row: 4 },
    { id: "MetaRight", label: "Win", width: 1.25, finger: "right-pinky", row: 4 },
    { id: "ContextMenu", label: "Menu", width: 1.25, finger: "right-pinky", row: 4 },
    { id: "ControlRight", label: "Ctrl", width: 1.25, finger: "right-pinky", row: 4 },
  ],
];

// Compute colX center for every key (useful for smooth finger targeting)
for (const row of MAIN_KEYBOARD_ROWS) {
  let cursor = 0;
  for (const key of row) {
    key.colX = cursor + key.width / 2;
    cursor += key.width;
  }
}

export const NUMPAD_KEYS: NumpadKeyDef[] = [
  { id: "NumLock", label: "Num\nLock", finger: "right-index", gridCol: "1", gridRow: "1" },
  { id: "NumpadDivide", label: "/", char: "/", finger: "right-middle", gridCol: "2", gridRow: "1" },
  { id: "NumpadMultiply", label: "*", char: "*", finger: "right-ring", gridCol: "3", gridRow: "1" },
  { id: "NumpadSubtract", label: "-", char: "-", finger: "right-pinky", gridCol: "4", gridRow: "1" },

  { id: "Numpad7", label: "7", char: "7", finger: "right-index", gridCol: "1", gridRow: "2" },
  { id: "Numpad8", label: "8", char: "8", finger: "right-middle", gridCol: "2", gridRow: "2" },
  { id: "Numpad9", label: "9", char: "9", finger: "right-ring", gridCol: "3", gridRow: "2" },
  { id: "NumpadAdd", label: "+", char: "+", finger: "right-pinky", gridCol: "4", gridRow: "2 / span 2", tall: true },

  { id: "Numpad4", label: "4", char: "4", finger: "right-index", gridCol: "1", gridRow: "3" },
  { id: "Numpad5", label: "5", char: "5", finger: "right-middle", gridCol: "2", gridRow: "3" },
  { id: "Numpad6", label: "6", char: "6", finger: "right-ring", gridCol: "3", gridRow: "3" },

  { id: "Numpad1", label: "1", char: "1", finger: "right-index", gridCol: "1", gridRow: "4" },
  { id: "Numpad2", label: "2", char: "2", finger: "right-middle", gridCol: "2", gridRow: "4" },
  { id: "Numpad3", label: "3", char: "3", finger: "right-ring", gridCol: "3", gridRow: "4" },
  { id: "NumpadEnter", label: "Enter", char: "\n", finger: "right-pinky", gridCol: "4", gridRow: "4 / span 2", tall: true },

  { id: "Numpad0", label: "0", char: "0", finger: "right-thumb", gridCol: "1 / span 2", gridRow: "5", wide: true },
  { id: "NumpadDecimal", label: ".", char: ".", finger: "right-ring", gridCol: "3", gridRow: "5" },
];

export interface ActiveKeyTarget {
  keyId: string;
  finger: FingerId;
  requiresShift: boolean;
  shiftKeyId?: "ShiftLeft" | "ShiftRight";
  shiftFinger?: FingerId;
  displayChar: string;
  row: number;
  colX: number;
  isNumpad: boolean;
}

const CHAR_TO_MAIN_KEY = new Map<string, { key: KeyDef; shifted: boolean }>();
for (const row of MAIN_KEYBOARD_ROWS) {
  for (const key of row) {
    if (key.char) {
      CHAR_TO_MAIN_KEY.set(key.char, { key, shifted: false });
    }
    if (key.shiftChar) {
      CHAR_TO_MAIN_KEY.set(key.shiftChar, { key, shifted: true });
    }
  }
}

const CHAR_TO_NUMPAD_KEY = new Map<string, NumpadKeyDef>();
for (const nk of NUMPAD_KEYS) {
  if (nk.char) {
    CHAR_TO_NUMPAD_KEY.set(nk.char, nk);
  }
}

export function isLeftHandFinger(finger: FingerId): boolean {
  return finger.startsWith("left-");
}

export function resolveActiveKeyTarget(
  char: string | undefined,
  preferNumpad = false
): ActiveKeyTarget | null {
  if (char === undefined) return null;

  if (preferNumpad) {
    const nk = CHAR_TO_NUMPAD_KEY.get(char);
    if (nk) {
      return {
        keyId: nk.id,
        finger: nk.finger,
        requiresShift: false,
        displayChar: char === "\n" ? "↵" : char,
        row: 2,
        colX: 16.5,
        isNumpad: true,
      };
    }
  }

  const found = CHAR_TO_MAIN_KEY.get(char);
  if (!found) return null;

  const { key, shifted } = found;
  let shiftKeyId: "ShiftLeft" | "ShiftRight" | undefined;
  let shiftFinger: FingerId | undefined;
  if (shifted) {
    if (isLeftHandFinger(key.finger)) {
      shiftKeyId = "ShiftRight";
      shiftFinger = "right-pinky";
    } else {
      shiftKeyId = "ShiftLeft";
      shiftFinger = "left-pinky";
    }
  }

  return {
    keyId: key.id,
    finger: key.finger,
    requiresShift: shifted,
    shiftKeyId,
    shiftFinger,
    displayChar: char === " " ? "Space" : char === "\n" ? "↵" : char,
    row: key.row,
    colX: key.colX ?? 7.5,
    isNumpad: false,
  };
}
