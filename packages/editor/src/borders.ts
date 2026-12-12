import type { Border } from "./types.ts";

/** A drawn line in the middle of the room Word gives a style it draws as waves or strokes, whatever width is stated. */
const centred = (room: number, line: number) => [0, (room - line) / 2, line, (room - line) / 2, 0];
const bevelled = (w: number) => [w + (w < 3 ? 1.5 : 3)];

/** The lines of each style Word does not draw as one line of the stated width `w`, as `borderParts` returns them. */
const PARTS: Record<string, (w: number) => number[]> = {
  double: (w) => [w, w, w],
  triple: (w) => [w, w, w, w, w],
  thinThickSmallGap: (w) => [w, 0.75, 0.75],
  thickThinSmallGap: (w) => [0.75, 0.75, w],
  thinThickThinSmallGap: (w) => [0.75, 0.75, w, 0.75, 0.75],
  thinThickMediumGap: (w) => [w, w / 2, w / 2],
  thickThinMediumGap: (w) => [w / 2, w / 2, w],
  thinThickThinMediumGap: (w) => [w / 2, w / 2, w, w / 2, w / 2],
  thinThickLargeGap: (w) => [1.5, w, 0.75],
  thickThinLargeGap: (w) => [0.75, w, 1.5],
  thinThickThinLargeGap: (w) => [0.75, w, 1.5, w, 0.75],
  wave: () => centred(3, 0.75),
  doubleWave: () => centred(5.25, 2.25),
  dashDotStroked: () => centred(3, 2.25),
  threeDEmboss: bevelled,
  threeDEngrave: bevelled,
};

/**
 * The widths in points of a border's lines and the gaps between them, in turn,
 * from its top or left. Word keeps that order on every side of a cell. Empty
 * for a border that draws nothing.
 */
export function borderParts(border: Border | undefined): number[] {
  if (!border || border.style === "nil" || border.style === "none") return [];
  const width = Math.max(0.25, border.size_eighths / 8);
  return PARTS[border.style]?.(width) ?? [width];
}

/** A border's whole width. */
export const borderWidth = (border: Border | undefined) => borderParts(border).reduce((a, b) => a + b, 0);
