// macos-gaps.mjs -- named macOS platform gaps for node:test `{ skip: macosGap(...) }`.
// Keep KNOWN_MACOS_GAPS apart from MACOS_GAPS: when a backlog row lands, deleting its
// entry from MACOS_GAPS lifts every test tagged with it without touching the test files.

export const KNOWN_MACOS_GAPS = Object.freeze([
  'git-wal',
  'event-store',
  'lock-driver',
  'confinement',
]);

const KNOWN_GAP_SET = new Set(KNOWN_MACOS_GAPS);

export const MACOS_GAPS = Object.freeze({
  'git-wal': Object.freeze({
    refusal: 'git-wal-unsupported',
    row: 'p-l3hszu75mw',
    message: 'macOS has no Git WAL yet',
  }),
  'event-store': Object.freeze({
    refusal: 'event-store-unsupported-platform',
    row: 'p-udfc3pk6f2',
    message: 'macOS has no Event Store yet',
  }),
  'lock-driver': Object.freeze({
    refusal: 'holders are not listable on macOS',
    row: 'p-ciwn2xwl4i',
    message: 'macOS lock driver cannot list holders yet',
  }),
  confinement: Object.freeze({
    refusal: 'posture-unavailable',
    row: 'p-gl243nld2h',
    message: 'macOS has no confinement backend yet',
  }),
});

/**
 * Returns `false` off macOS or when none of the named gaps is still open in `gaps`;
 * otherwise returns a skip reason naming each open cause and its backlog row id.
 * Throws if any name is not in `KNOWN_MACOS_GAPS`, even off macOS.
 */
export function macosGap(...args) {
  let options = {};
  if (args.length > 0 && args.at(-1) !== null && typeof args.at(-1) === 'object' && !Array.isArray(args.at(-1))) {
    options = args.pop();
  }
  const { platform = process.platform, gaps = MACOS_GAPS } = options;
  const names = args;
  if (names.length === 0) {
    throw new TypeError('macosGap requires at least one gap name');
  }
  for (const name of names) {
    if (typeof name !== 'string' || !KNOWN_GAP_SET.has(name)) {
      throw new TypeError(`Unknown macOS gap "${String(name)}". Known gaps: ${KNOWN_MACOS_GAPS.join(', ')}`);
    }
  }
  if (platform !== 'darwin') return false;
  const open = names.map((name) => (Object.hasOwn(gaps, name) ? gaps[name] : null)).filter(Boolean);
  if (open.length === 0) return false;
  return open.map((entry) => `${entry.message} (${entry.refusal}): ${entry.row}`).join('; ');
}
