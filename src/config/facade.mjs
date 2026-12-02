// The Node facade over the native `config` namespace (docs/platform/config/spec.md section 12): the one module that
// reads or writes a config file from Node. Each function is one door call plus marshalling: the effective value
// comes from the fgos-config crate (project over global over standard, the accounts layer when unconfined, `command`
// values from the main checkout), never from a JavaScript merge, a cache or a validator in this module. A process
// that cannot load the addon fails every call with the door's own named error; there is no JavaScript fallback.
import path from 'node:path';
import { fromDoorJson, nativeDoor } from '../native/door.mjs';

/** The variable a confined launch sets to `1` in every worker; the crate's `CONFINED_MARKER` and the launch driver name the same one. Read only where the OS gives no confinement fact (non-Linux). */
export const CONFINED_MARKER_ENV = 'FGOS_CONFINED';

/** Ids the door itself reports: a request that breaks the entry's contract, an operating-system error, a main checkout that could not be established, a caught panic. None says anything about a config file. */
const DOOR_IDS = new Set(['config-request-invalid', 'config-io', 'config-trusted-root-unresolved', 'config-internal-error']);

/** A refusal of the door: `code` is the failure id and `refusals` lists every one with its file, 1-based position, path and keyword, never a value. */
export class ConfigDoorError extends Error {
  constructor({ id, keyword, refusals = [], ...own }) {
    const list = refusals.length > 0 ? refusals : [{ id, keyword, ...own }];
    const where = (r) => [r.file ? `${r.file}${Number.isInteger(r.line) ? `:${r.line}:${r.column}` : ''}` : '', r.path ?? ''].filter(Boolean).join(' ');
    super(list.map((r) => [r.id, where(r), r.keyword ? `(${r.keyword})` : '', r.message ?? ''].filter(Boolean).join(' ')).join('; '));
    Object.assign(this, { name: 'ConfigDoorError', code: id, refusals: list });
  }
}

/** Whether `err` says a config file is unusable (it does not parse, breaks a schema, sits in the wrong scope), as opposed to the door failing: the readers that keep a documented fail-closed value test this, and nothing else swallows an error. */
export const isConfigRefusal = (err) => err instanceof ConfigDoorError && !DOOR_IDS.has(err.code);

/** Where the door cannot read a config file at all (the file read path exists on Unix only), every snapshot refuses with this id. The readers that keep a default for a refused config then use it, so the process says so once instead of doing it silently. */
const PLATFORM_UNSUPPORTED = 'config-platform-unsupported';
let platformWarned = false;

/** The machine's own (initial) PID namespace on Linux; the same constant `fgos-process` compares (`INIT_PID_NS`). */
const INIT_PID_NS = 'pid:[4026531836]';

/**
 * The session class. On Linux it is the operating system's fact, the PID namespace the process-facts door reports for
 * this process: any namespace but the machine's own is confined, and a worker cannot unset that. The marker is the named
 * fallback where no such fact exists (another platform, or a namespace the door could not read).
 */
function sessionClass() {
  if (process.platform === 'linux') {
    let pidNs;
    try { pidNs = nativeDoor().process.selfRecord()?.pidNs; } catch { pidNs = undefined; }
    if (typeof pidNs === 'string' && /^pid:\[\d+\]$/.test(pidNs)) return pidNs === INIT_PID_NS ? 'unconfined' : 'confined';
  }
  return process.env[CONFINED_MARKER_ENV] === '1' ? 'confined' : 'unconfined';
}

/** The variables the home directory comes from; the crate decides which one counts on this platform. */
const HOME_KEYS = ['HOME', 'USERPROFILE'];
let lastHome = null;

/**
 * The global fgOS directory (`~/.fgos`): where it is is decided once, by the config crate, from the home variables of
 * the environment read now (a caller may change `HOME` after this module loaded). Asked again only when one of them changes.
 * An unset or blank home is a `config-io` refusal; there is no passwd fallback.
 */
export function globalFgosDir() {
  const env = Object.fromEntries(HOME_KEYS.filter((key) => process.env[key] !== undefined).map((key) => [key, process.env[key]]));
  const key = JSON.stringify(env);
  if (lastHome?.key !== key) lastHome = { key, dir: door('globalDir', { env }) };
  return lastHome.dir;
}

/** One door call: the request as given, the door's answer parsed, a refusal as a ConfigDoorError. */
function door(entry, request) {
  let text;
  try {
    text = nativeDoor().config[entry](request);
  } catch (err) {
    let failure;
    try { failure = JSON.parse(err.message); } catch { /* the door's own error: the addon is missing or does not match */ }
    if (typeof failure?.id !== 'string') throw err;
    if (failure.id === PLATFORM_UNSUPPORTED && !platformWarned) {
      platformWarned = true;
      process.emitWarning(`${PLATFORM_UNSUPPORTED}: this platform cannot read config files; where a reader keeps a default for a refused config, it uses that default`, { code: PLATFORM_UNSUPPORTED });
    }
    throw new ConfigDoorError(failure);
  }
  return fromDoorJson(text, { nullPrototype: true });
}

/** A door call with roots: the defaults are computed here, per call, since tests and callers override `HOME` after this module loaded. */
function call(entry, { globalDir = globalFgosDir(), class: sessionKind = sessionClass(), ...fields }) {
  return door(entry, { globalDir, class: sessionKind, ...Object.fromEntries(Object.entries(fields).filter(([, value]) => value !== undefined)) });
}

/**
 * The effective config of a project: `{ value, revisions, accounts, notices, origins? }`. `sections` narrows `value` to those
 * top-level keys; `origins` (paths such as `runner.executor`) adds where each value under them came from
 * (`{ path, layer, role, file, line, column, described }`). Objects have no prototype. A file that is unusable throws a
 * ConfigDoorError; nothing here returns an empty value for a broken file.
 */
export function readConfig({ projectRoot, ...options }) {
  if (typeof projectRoot !== 'string') throw new TypeError('readConfig needs the projectRoot; readMachineConfig reads the machine alone');
  return call('snapshot', { projectRoot, ...options });
}

/** The effective config of the machine alone (global file, accounts when unconfined, standard), never reading a project. */
export const readMachineConfig = (options = {}) => call('snapshot', options);

/** Whether `projectRoot` has a project config file: a YAML file or a legacy JSON one. A migration tombstone is no source. */
export const projectConfigPresent = (projectRoot, options = {}) => readConfig({ ...options, projectRoot, sections: [] }).revisions.project !== 'absent';

/**
 * The raw project config file of `dir`, unvalidated: `{ path, format: 'yaml'|'json', text }`, or `null` when `.fgos` holds
 * no source (a migration tombstone alone is none). The crate chooses the source: both files present, a symlink or an
 * oversized file throws a ConfigDoorError. This is the one read that goes around the validating door, for the conversion
 * of keys the door refuses on purpose; everything else asks the door. A root that is not a directory, an unreadable `.fgos`
 * or a non-UTF-8 file now throws the crate's refusal instead of returning null or lossy text. It needs no HOME.
 */
export function readProjectConfigSource(dir) {
  const source = door('source', { projectRoot: path.resolve(dir) });
  return source === null ? null : { path: source.path, format: source.format, text: source.text };
}

/** The bundled standard's value at a dotted path (`runner.modelPolicies.claude.advanced`), reading no file: `{ present, value }`. */
export const readStandardValue = (path) => door('standardValue', { path });

/** The account pools alone, valid with no usable project or global file: `{ present, state, revision, runner }`. */
export const readMachineAccounts = (options = {}) => call('accounts', options);

/** The findings of a project's and the machine's config files with the doctor severity: `{ findings: [{ row, severity, file, line, column, path, fix, detail }] }`; `rows` keeps only the named ones. */
export const checkConfig = (options) => call('check', options);

/** Applies the named repairs (`ids`) a check offered: `{ changed: [{ fix, path }], skipped }`. A confined session is refused. */
export const fixConfig = (options) => call('fix', options);


/** The `eventStore` section of a project, every key set: `{ remote, seal: { intervalSec, coalesceSec }, sync: { intervalSec }, rebuild: { maxAttempts } }`. A refused file reaches a `strict` caller, and any caller when the refusal names an `eventStore` value; otherwise the answer is a config that never publishes (`sync.intervalSec` 0). */
export const readEventStoreSection = (options) => call('eventStore', options);

/** The `eventStore` section of an in-memory config object over the bundled standard, with the section's minimums: the same shape as `readEventStoreSection`; a value that breaks a rule is a `ConfigDoorError` with code `event-store-config` and the dotted key as `refusals[0].keyword`. */
export const validateEventStoreSection = (config) => door('eventStoreConfig', { config });
