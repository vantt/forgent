// windows-gaps.mjs -- named Windows platform gaps for node:test `{ skip: windowsGap(...) }`.
// Keep KNOWN_WINDOWS_GAPS apart from WINDOWS_GAPS: when a backlog row lands, deleting its
// entry from WINDOWS_GAPS lifts every test tagged with it without touching the test files.

export const KNOWN_WINDOWS_GAPS = Object.freeze([
  'confinement',
  'path-shim',
  'borrowed-hooks',
  'stray-scan',
  'signal-delivery',
  'door-kill',
  'script-executable',
  'mailbox-record',
  'argv-backslash',
  'git-loan-ports',
  'hook-shim-probe',
]);

const KNOWN_GAP_SET = new Set(KNOWN_WINDOWS_GAPS);

export const WINDOWS_GAPS = Object.freeze({
  'git-loan-ports': Object.freeze({
    refusal: 'git-lock-handover-unsupported',
    row: 'p-m5r2notjov',
    message: 'the addon refuses the Git Refs, Remote and Publication ports on Windows because a lock the Node caller holds cannot be loaned to their borrowed child yet',
  }),
  confinement: Object.freeze({
    refusal: 'posture-unavailable',
    row: 'p-5pyfijglea',
    message: 'Windows has no confinement backend, and the terminal fixtures drive a herdr stand-in written for a POSIX shell',
  }),
  'path-shim': Object.freeze({
    refusal: 'spawn-finds-only-exe-on-path',
    row: 'p-emr6bbfm2i',
    message: 'a Windows spawn resolves a bare program name to a .exe only, so a PATH-shim script cannot stand in for git, node or cargo',
  }),
  'borrowed-hooks': Object.freeze({
    refusal: 'hook-not-run',
    row: 'p-ohogugiojk',
    message: 'a commit made through a borrowed Git child on Windows never runs the repository hooks, so a test that needs a hook to run or to reject cannot hold',
  }),
  'stray-scan': Object.freeze({
    refusal: 'process-scan-unsupported',
    row: 'p-j2xqktybbx',
    message: 'the process door cannot scan Windows processes, so a test run cannot find the strays still running in its temp dir',
  }),
  'signal-delivery': Object.freeze({
    refusal: 'no-signals-on-windows',
    row: 'p-oeoakl474h',
    message: 'Windows has no signals: a terminated process runs no handler, so a test process cannot remove its private temp dir when it is killed',
  }),
  'script-executable': Object.freeze({
    refusal: 'spawn-runs-only-exe',
    row: 'p-ydahg7epbc',
    message: 'a Windows spawn runs only an executable image, so a .mjs or extensionless shell script cannot stand in for the host binary or the project shim',
  }),
  'mailbox-record': Object.freeze({
    refusal: 'mailbox-status-no-answer',
    row: 'p-ha5c5pogm6',
    message: 'on Windows `fgos mailbox status` answers no record, so the doctor mailbox-hook row cannot read it',
  }),
  'argv-backslash': Object.freeze({
    refusal: 'msys-halves-backslashes',
    row: 'p-4zil3e3yjs',
    message: 'Git Bash started from Node halves a run of backslashes in a -c argument, so the delete guard glob for a JSON-escaped newline before a shell word reads one backslash and does not match',
  }),
  'door-kill': Object.freeze({
    refusal: 'process-door-has-no-windows-signal',
    row: 'p-hb7pdnuqut',
    message: 'the per-file watchdog ends a hung file with taskkill on Windows, not through the process door signal a test can hold open',
  }),
  'hook-shim-probe': Object.freeze({
    refusal: 'shim-probe-starts-sh-launcher',
    row: 'p-gpqxbct52x',
    message: 'the doctor probes the project shim by starting its sh launcher, which a Windows spawn cannot run, so the agent hook rows and the shell pin stay red after an init and no doctor there reads ok',
  }),
});

/**
 * Returns `false` off Windows or when none of the named gaps is still open in `gaps`;
 * otherwise returns a skip reason naming each open cause and its backlog row id.
 * Throws if any name is not in `KNOWN_WINDOWS_GAPS`, even off Windows.
 */
export function windowsGap(...args) {
  let options = {};
  if (args.length > 0 && args.at(-1) !== null && typeof args.at(-1) === 'object' && !Array.isArray(args.at(-1))) {
    options = args.pop();
  }
  const { platform = process.platform, gaps = WINDOWS_GAPS } = options;
  const names = args;
  if (names.length === 0) {
    throw new TypeError('windowsGap requires at least one gap name');
  }
  for (const name of names) {
    if (typeof name !== 'string' || !KNOWN_GAP_SET.has(name)) {
      throw new TypeError(`Unknown Windows gap "${String(name)}". Known gaps: ${KNOWN_WINDOWS_GAPS.join(', ')}`);
    }
  }
  if (platform !== 'win32') return false;
  const open = names.map((name) => (Object.hasOwn(gaps, name) ? gaps[name] : null)).filter(Boolean);
  if (open.length === 0) return false;
  return open.map((entry) => `${entry.message} (${entry.refusal}): ${entry.row}`).join('; ');
}
