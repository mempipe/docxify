// One colour for each person, from their name alone. The balloons, the
// shading of commented text, the carets and a host's list of people all ask
// here, so a person looks the same everywhere, and nobody's colour moves when
// someone else comments or joins.

/** Readable as text and as a bar on white paper and on a dark panel. */
export const PALETTE = ["#c0423f", "#3376cd", "#7a4fa3", "#b5651d", "#1f7a7a", "#a63d74", "#5c6f2b", "#4d5a99"];

/** Two people can share a colour: there are more names than colours. */
export function authorColor(name: string, palette: readonly string[] = PALETTE): string {
  // FNV-1a, so names that differ by a letter land far apart.
  let hash = 0x811c9dc5;
  for (const unit of name) hash = Math.imul(hash ^ unit.codePointAt(0)!, 0x01000193);
  return palette[(hash >>> 0) % palette.length];
}
