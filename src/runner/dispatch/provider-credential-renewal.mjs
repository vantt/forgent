// Keeping a rotating provider login alive across throwaway private homes.
//
// Dispatch copies an account's credential files into a private home that is deleted afterwards. A login
// whose refresh token is single use (pi, omp and Codex all are; a Claude Code login is kept the same way) breaks if the renewal happens inside such
// a copy: the provider retires the source's refresh token and the new pair goes away with the home. Two
// halves keep the source usable:
//
//   refresh-ahead  Before a private home is built from an account whose login is close to expiry, renew it
//                  once inside a scratch copy that fgOS owns, under the account lock, and apply the new
//                  entry to the real store. The real store is never made to look expired, so the owner's
//                  own CLI does not renew because of us, and a failed renewal leaves it untouched.
//   write-back     When a private home is removed, a login a pane renewed inside it is staged beside the
//                  source as a copy of agent origin. The agent could have put any login there, so the next
//                  refresh-ahead applies it only once a renewal made with its own refresh token returns a
//                  token of the leased account (applyAgentCopies); a login whose tokens name no account the
//                  provider vouches for is kept for the owner.
//
// Applying is always compare-before-write: only an entry whose expiry is strictly later than the source's
// and whose refresh token is a different one replaces it (a fresh renewal result must also still be in the
// future), only that entry changes, and a copy that cannot be read, has an unexpected shape or lacks a
// refresh token the source has never touches the source. A copy is removed only when the source was read
// and proves the copy is not newer, or when the copy itself is unusable; when the source cannot be read or
// its entry cannot be identified, the copy is kept for the next holder of the account lock. Nothing here
// prints, logs or returns a token value; results carry fixed codes, and a parser's own message is never
// passed on because it quotes the input.

import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { replaceDurably } from '../../native/door.mjs';
import { createRequire } from 'node:module';

import { resolveHolderLiveness } from '../../native/process-identity.mjs';
import { readAgentFileSync } from '../../native/proof-helpers.mjs';
import { acquireAccountLock, tryAcquireAccountLock, credentialStoreDir, expandCredentialHome } from './provider-capacity.mjs';
import {
  credentialProbeCommand,
  runCredentialProbe,
  withKillTimeout,
  DEFAULT_CREDENTIAL_PROBE_TIMEOUT_MS,
} from './provider-credential-probe.mjs';

const require = createRequire(import.meta.url);

const MINUTE_MS = 60 * 1000;
const DAY_MS = 24 * 60 * MINUTE_MS;

// Codex renews a login on its own when the access token is within five minutes of expiry, and falls back
// to the age of `last_refresh` when the token cannot be read. Source: openai/codex,
// codex-rs/login/src/auth/manager.rs: `TOKEN_REFRESH_INTERVAL: i64 = 8` (days) used by
// `should_refresh_proactively` as `last_refresh < now - 8 days`. A login is treated as due at whichever
// of the two comes first, so the answer holds for a Codex build that uses either rule.
export const CODEX_REFRESH_INTERVAL_MS = 8 * DAY_MS;

export const DEFAULT_REFRESH_AHEAD_MIN_THRESHOLD_MS = 60 * MINUTE_MS;
export const DEFAULT_RENEWAL_COOLDOWN_MS = 30 * MINUTE_MS;
const THRESHOLD_MARGIN_MS = 5 * MINUTE_MS;
const LOCK_MARGIN_MS = 30 * 1000;
// Access-token life a running seat's login must still have beyond one probe call before it is taken: the call then
// uses that token as it is and never renews the copy, which would spend the seat's single-use refresh token.
const LIVE_SEAT_LIFE_MARGIN_MS = 10 * 60 * 1000;

const COOLDOWN_FILE = 'cooldown.json';
const PENDING_DIR = 'pending';
const SCRATCH_PREFIX = 'scratch-';
export const MAX_PENDING_COPIES = 5;
const TORN_DIR = 'torn';

const defaultLoadSqlite = () => {
  try {
    return require('node:sqlite');
  } catch {
    return null;
  }
};

const isObject = (value) => value !== null && typeof value === 'object' && !Array.isArray(value);
const fail = (code) => ({ ok: false, code });

/** The refresh-ahead window: at least an hour, and always longer than one renewal call plus a margin. */
export function defaultRefreshAheadThresholdMs(probeTimeoutMs = DEFAULT_CREDENTIAL_PROBE_TIMEOUT_MS) {
  return Math.max(DEFAULT_REFRESH_AHEAD_MIN_THRESHOLD_MS, probeTimeoutMs + THRESHOLD_MARGIN_MS);
}

// ---------------------------------------------------------------------------------------------------
// Files
// ---------------------------------------------------------------------------------------------------

// A copy in a private home was written by the confined agent: it is read through the agent-file door (no
// link followed, no blocking on a pipe, regular files only, at most this many bytes). A link, a non-file or
// an oversized file there is no login (`unsafe-file`), whatever it points at.
const MAX_COPY_FILE_BYTES = 64 * 1024 * 1024;
const UNSAFE_COPY_ERRORS = new Set(['ELOOP', 'ENOTREGULAR', 'E2BIG']);

function readCopyBytes(file) {
  return readAgentFileSync(file, MAX_COPY_FILE_BYTES);
}

// The code of a failed read: only a file that is not there is proven empty; a copy that is not a plain,
// bounded file is unsafe; any other read error (EACCES, EIO, EMFILE) may pass.
function readFailCode(err) {
  if (err?.code === 'ENOENT') return 'missing-file';
  return UNSAFE_COPY_ERRORS.has(err?.code) ? 'unsafe-file' : 'unreadable-file';
}

function readJsonFile(file, { agent = false } = {}) {
  let raw;
  try {
    raw = agent ? readCopyBytes(file).toString('utf8') : fs.readFileSync(file, 'utf8');
  } catch (err) {
    return fail(readFailCode(err));
  }
  try {
    return { ok: true, raw, doc: JSON.parse(raw) };
  } catch {
    // The parser's message quotes nearby input; only the code is reported.
    return fail('unreadable-json');
  }
}

function indentOf(raw) {
  return /^\s*\n\s+"/.test(raw) || /\{\n\s+"/.test(raw) ? 2 : 0;
}

function serializeJson(doc, raw) {
  const text = JSON.stringify(doc, null, indentOf(raw) || undefined);
  return raw.endsWith('\n') ? `${text}\n` : text;
}

export function writeFileAtomic(file, content) {
  replaceDurably(path.dirname(file), path.basename(file), content, 0o600);
}

/**
 * A consistent copy of a SQLite file, including what is still in its write-ahead log. Returns false (and
 * leaves nothing behind) when the module is unavailable or the snapshot cannot be taken.
 */
export function snapshotSqliteFile(source, destination, { loadSqlite = defaultLoadSqlite } = {}) {
  const sqlite = loadSqlite();
  if (!sqlite) return false;
  let db;
  try {
    db = new sqlite.DatabaseSync(source, { readOnly: true, timeout: 5000 });
    db.exec(`VACUUM INTO '${String(destination).replace(/'/g, "''")}'`);
    fs.chmodSync(destination, 0o600);
    return true;
  } catch {
    try { fs.rmSync(destination, { force: true }); } catch { /* nothing left to do */ }
    return false;
  } finally {
    try { db?.close(); } catch { /* already closed */ }
  }
}

/**
 * Copy an explicit allow-list of files from a credential home into `destinationRoot`, at the same
 * relative paths, and return the list of those copied. A missing, escaping or non-regular entry throws
 * `makeError(message)`; with `skipMissing`, a listed path that does not exist at all is left out instead
 * (a dangling link, a link out of the home or a non-file still throws). A listed `agent.db` is copied as a
 * SQLite snapshot (consistent, WAL included) when the module is available, and as a plain file otherwise.
 */
export function copyCredentialFiles(destinationRoot, sourceHome, files, { makeError = (message) => new Error(message), ensureDir, loadSqlite, skipMissing = false } = {}) {
  let realHome;
  try {
    realHome = fs.realpathSync(sourceHome);
  } catch (err) {
    throw makeError(`selected credential home is not readable: ${err.message}`);
  }
  const mkdir = ensureDir ?? ((dir) => fs.mkdirSync(dir, { recursive: true, mode: 0o700 }));
  const copied = [];
  for (const rel of files) {
    if (typeof rel !== 'string' || !rel.trim() || path.isAbsolute(rel) || rel.split(/[\\/]/).includes('..')) {
      throw makeError(`credential file ${JSON.stringify(rel)} must be a relative path without "..".`);
    }
    if (skipMissing) {
      try {
        fs.lstatSync(path.join(realHome, rel));
      } catch (err) {
        if (err.code === 'ENOENT') continue;
      }
    }
    let realSource;
    try {
      realSource = fs.realpathSync(path.join(realHome, rel));
    } catch {
      throw makeError(`selected credential file "${rel}" is missing`);
    }
    if (!realSource.startsWith(realHome + path.sep) || !fs.statSync(realSource).isFile()) {
      throw makeError(`selected credential file "${rel}" is not a regular file inside the credential home`);
    }
    const destination = path.join(destinationRoot, rel);
    try {
      mkdir(path.dirname(destination));
      const isStore = path.basename(rel) === 'agent.db';
      const snapshotted = isStore && snapshotSqliteFile(realSource, destination, { loadSqlite });
      if (!snapshotted) {
        // Without node:sqlite the plain copy is all there is. With it, a failed snapshot means the copy
        // may lack what is still in the write-ahead log: say so (the name only, no value) and go on.
        if (isStore && (loadSqlite ?? defaultLoadSqlite)()) {
          process.stderr.write('fgos: credential snapshot of agent.db failed (credential-snapshot-failed); copying the file as it is\n');
        }
        fs.copyFileSync(realSource, destination);
      }
      // Credentials stay owner-only; a listed helper binary keeps its exec bit.
      fs.chmodSync(destination, fs.statSync(realSource).mode & 0o100 ? 0o700 : 0o600);
    } catch (copyErr) {
      throw makeError(`selected credential file "${rel}" could not be copied: ${copyErr.message}`);
    }
    copied.push(rel);
  }
  return copied;
}

// ---------------------------------------------------------------------------------------------------
// Layouts. Each knows where its login lives, when it expires, how to make a copy look due, and how to
// merge a newer entry into the source. A read result is `{ok, entries}` where an entry is
// `{key, expiresMs, dueMs}`; `dueMs` is when the CLI itself would renew it.
// ---------------------------------------------------------------------------------------------------

function jwtPayload(token) {
  if (typeof token !== 'string') return null;
  const parts = token.split('.');
  if (parts.length < 2) return null;
  try {
    const payload = JSON.parse(Buffer.from(parts[1], 'base64url').toString('utf8'));
    return isObject(payload) ? { parts, payload } : null;
  } catch {
    return null;
  }
}

function jwtExpiryMs(token) {
  const decoded = jwtPayload(token);
  return Number.isFinite(decoded?.payload.exp) ? decoded.payload.exp * 1000 : null;
}

const toMs = (expires) => (expires < 1e12 ? expires * 1000 : expires);

// The refresh token of an entry, only ever compared in memory, never returned or printed. A store whose
// refresh field cannot be found yields null; null on both sides lets the expiry rule alone decide, while a
// copy without a refresh token never replaces a source entry that has one.
function refreshOf(object) {
  for (const name of ['refresh', 'refresh_token', 'refreshToken']) {
    if (typeof object?.[name] === 'string') return object[name];
  }
  return null;
}
const refreshDiffers = (copy, source) => (copy === null ? source === null : source === null || copy !== source);

// A copy entry replaces the source's only when its expiry is strictly later and its refresh token is a
// different one (a copy that still holds the source's own refresh token has renewed nothing: a marked-due
// scratch copy whose call never ran looks "later" only by accident). `requireFuture` is for a fresh
// renewal, where an expiry already past means "not renewed"; a copy staged earlier (a pane's home, a
// leftover) is applied even when its access token has since expired, because its refresh token is the
// newer one and the source's is already spent.
function isReplacement(copyEntry, sourceEntry, { now, requireFuture }) {
  return copyEntry.expiresMs > sourceEntry.expiresMs
    && (!requireFuture || copyEntry.expiresMs > now)
    && refreshDiffers(copyEntry.refresh, sourceEntry.refresh);
}

const nonEmpty = (value) => (typeof value === 'string' && value !== '' ? value : null);

// The account an access token was issued to, as the provider signed it: the ChatGPT account claim of an OpenAI
// token (Codex, and the `openai-codex` entries of pi and omp). A plain field beside the token (`accountId`) is
// the agent's word and never counts; a provider whose tokens carry no such claim (xai's OAuth tokens are opaque,
// omp asks an endpoint for their identity) names no account, so its copies are never applied automatically.
const CODEX_AUTH_CLAIM = 'https://api.openai.com/auth';
const tokenAccount = (token) => nonEmpty(jwtPayload(token)?.payload?.[CODEX_AUTH_CLAIM]?.chatgpt_account_id);

// pi: `auth.json`, an object keyed by provider id; an `oauth` entry carries `expires` (ms, or seconds when
// below 1e12). An API key entry has no expiry and is not renewable here.
const piLayout = {
  name: 'pi-auth-json',
  files: ['auth.json'],
  identity: (entry) => tokenAccount(entry.value?.access),
  read(home, { agent } = {}) {
    const parsed = readJsonFile(path.join(home, 'auth.json'), { agent });
    if (!parsed.ok) return parsed;
    if (!isObject(parsed.doc)) return fail('unexpected-shape');
    const entries = [];
    let hasOauth = false;
    for (const [key, value] of Object.entries(parsed.doc)) {
      if (isObject(value) && value.type === 'oauth') hasOauth = true;
      if (isObject(value) && value.type === 'oauth' && Number.isFinite(value.expires)) {
        const expiresMs = toMs(value.expires);
        entries.push({ key, owner: key, expiresMs, dueMs: expiresMs, refresh: refreshOf(value), value });
      }
    }
    if (!hasOauth) return fail('unsupported-layout');
    return entries.length > 0 ? { ok: true, entries, doc: parsed.doc, raw: parsed.raw } : fail('unexpected-shape');
  },
  markDue(home, keys) {
    const file = path.join(home, 'auth.json');
    const parsed = readJsonFile(file);
    if (!parsed.ok) throw new Error(parsed.code);
    for (const key of keys) {
      const entry = parsed.doc[key];
      if (!isObject(entry)) continue;
      entry.expires = entry.expires < 1e12 ? Math.floor(Date.now() / 1000) - 3600 : Date.now() - 60 * MINUTE_MS;
    }
    fs.writeFileSync(file, serializeJson(parsed.doc, parsed.raw), { mode: 0o600 });
  },
  apply(sourceHome, copyRead, { now, key, requireFuture }) {
    const file = path.join(sourceHome, 'auth.json');
    for (let attempt = 0; attempt < 3; attempt += 1) {
      const source = readJsonFile(file);
      if (!source.ok) throw new Error(source.code);
      if (!isObject(source.doc)) throw new Error('unexpected-shape');
      const applied = [];
      for (const entry of copyRead.entries) {
        if (key !== undefined && entry.key !== key) continue;
        const current = source.doc[entry.key];
        if (!isObject(current) || current.type !== 'oauth' || !Number.isFinite(current.expires)) {
          if (key !== undefined) throw new Error('entry-unidentified');
          continue;
        }
        if (isReplacement(entry, { expiresMs: toMs(current.expires), refresh: refreshOf(current) }, { now, requireFuture })) {
          source.doc[entry.key] = entry.value;
          applied.push(entry.key);
        }
      }
      if (applied.length === 0) return applied;
      if (writeIfUnchanged(file, source.raw, serializeJson(source.doc, source.raw))) return applied;
    }
    throw new Error('source-changing');
  },
  stage(copyHome, stagingDir) {
    stageCopyFile(path.join(copyHome, 'auth.json'), path.join(stagingDir, 'auth.json'));
  },
};

// One file of a private home into the staging directory, through the agent-file door.
function stageCopyFile(from, to) {
  fs.writeFileSync(to, readCopyBytes(from), { mode: 0o600, flag: 'wx' });
}

// The file is replaced only when it still holds what the merge was based on; the owner's own CLI does not
// take the account lock, so a change in between means the merge is recomputed from the new content.
function writeIfUnchanged(file, expectedRaw, content) {
  if (fs.readFileSync(file, 'utf8') !== expectedRaw) return false;
  writeFileAtomic(file, content);
  return true;
}

// Codex: `auth.json` with `tokens.access_token` (a JWT whose `exp` says when it expires) and
// `last_refresh`. Renewal replaces `tokens` and `last_refresh` together.
const codexLayout = {
  name: 'codex-auth-json',
  files: ['auth.json'],
  identity: (entry) => tokenAccount(entry.value?.tokens?.access_token),
  read(home, { agent } = {}) {
    const parsed = readJsonFile(path.join(home, 'auth.json'), { agent });
    if (!parsed.ok) return parsed;
    const tokens = parsed.doc?.tokens;
    if (!isObject(parsed.doc) || !isObject(tokens) || typeof tokens.access_token !== 'string') return fail('unexpected-shape');
    const exp = jwtExpiryMs(tokens.access_token);
    const lastRefresh = Date.parse(parsed.doc.last_refresh ?? '');
    const byAge = Number.isFinite(lastRefresh) ? lastRefresh + CODEX_REFRESH_INTERVAL_MS : null;
    if (exp === null && byAge === null) return fail('unexpected-shape');
    const dueMs = Math.min(exp ?? Infinity, byAge ?? Infinity);
    return {
      ok: true,
      entries: [{ key: 'codex', owner: null, expiresMs: exp ?? byAge, dueMs, refresh: refreshOf(tokens), value: { tokens, last_refresh: parsed.doc.last_refresh } }],
      doc: parsed.doc,
      raw: parsed.raw,
    };
  },
  // Both rules are made to say "due": `last_refresh` is set long ago and the access token's `exp` claim is
  // moved into the past. Only this scratch copy is edited, and only its payload segment (Codex reads the
  // claim without verifying the signature), so the refresh token is untouched.
  markDue(home) {
    const file = path.join(home, 'auth.json');
    const parsed = readJsonFile(file);
    if (!parsed.ok) throw new Error(parsed.code);
    parsed.doc.last_refresh = '2000-01-01T00:00:00Z';
    const decoded = jwtPayload(parsed.doc.tokens?.access_token);
    if (decoded) {
      decoded.payload.exp = Math.floor(Date.now() / 1000) - 3600;
      decoded.parts[1] = Buffer.from(JSON.stringify(decoded.payload), 'utf8').toString('base64url');
      parsed.doc.tokens.access_token = decoded.parts.join('.');
    }
    fs.writeFileSync(file, serializeJson(parsed.doc, parsed.raw), { mode: 0o600 });
  },
  apply(sourceHome, copyRead, { now, requireFuture }) {
    const file = path.join(sourceHome, 'auth.json');
    for (let attempt = 0; attempt < 3; attempt += 1) {
      const source = codexLayout.read(sourceHome);
      if (!source.ok) throw new Error(source.code);
      const current = source.entries[0];
      const next = copyRead.entries[0];
      if (!next || !isReplacement(next, current, { now, requireFuture })) return [];
      source.doc.tokens = next.value.tokens;
      if (next.value.last_refresh !== undefined) source.doc.last_refresh = next.value.last_refresh;
      if (writeIfUnchanged(file, source.raw, serializeJson(source.doc, source.raw))) return ['codex'];
    }
    throw new Error('source-changing');
  },
  stage(copyHome, stagingDir) {
    stageCopyFile(path.join(copyHome, 'auth.json'), path.join(stagingDir, 'auth.json'));
  },
};

// omp: `agent.db`, a SQLite file; table `auth_credentials`, one row per credential, `data` a JSON text
// with `expires` (ms). A row is renewable when `credential_type = 'oauth'` and it is not disabled.
const OMP_SELECT = "SELECT * FROM auth_credentials WHERE credential_type = 'oauth' AND disabled_cause IS NULL";
const ompKey = (row) => `${row.id}\u0000${row.provider}`;

function withDatabase(file, { loadSqlite, readOnly }, fn) {
  const sqlite = loadSqlite();
  if (!sqlite) throw Object.assign(new Error('sqlite-unavailable'), { code: 'sqlite-unavailable' });
  const db = new sqlite.DatabaseSync(file, readOnly ? { readOnly: true, timeout: 5000 } : { timeout: 5000 });
  try {
    if (!readOnly) db.exec('PRAGMA busy_timeout = 5000');
    return fn(db);
  } finally {
    try { db.close(); } catch { /* already closed */ }
  }
}

function ompEntries(db) {
  const entries = [];
  for (const row of db.prepare(OMP_SELECT).all()) {
    let data;
    try {
      data = JSON.parse(String(row.data));
    } catch {
      continue;
    }
    if (isObject(data) && Number.isFinite(data.expires)) {
      entries.push({ key: ompKey(row), owner: String(row.provider), expiresMs: data.expires, dueMs: data.expires, refresh: refreshOf(data), value: { id: row.id, provider: row.provider, data: String(row.data), row } });
    }
  }
  return entries;
}

function ompIdentity(entry) {
  try { return tokenAccount(JSON.parse(entry.value?.data)?.access); } catch { return null; }
}

const ompLayout = {
  name: 'omp-agent-db',
  files: ['agent.db'],
  identity: ompIdentity,
  // Written beside the store while it is open. A login renewed after the last checkpoint lives only in the
  // write-ahead log. A hot rollback journal holds the pages as they were before the transaction, so it is kept
  // for the files it guards, not for a newer login: a copy staged with one stays for hand recovery. The
  // shared-memory index (`-shm`) carries no data, and SQLite rebuilds it from the log.
  sidecars: ['agent.db-wal', 'agent.db-journal'],
  read(home, { loadSqlite, agent }) {
    const file = path.join(home, 'agent.db');
    try {
      if (agent) ompAgentFilesCheck(home);
      else fs.statSync(file);
    } catch (err) {
      return fail(readFailCode(err));
    }
    try {
      const entries = withDatabase(file, { loadSqlite, readOnly: true }, ompEntries);
      return entries.length > 0 ? { ok: true, entries } : fail('unexpected-shape');
    } catch (err) {
      return fail(err?.code === 'sqlite-unavailable' ? 'sqlite-unavailable' : 'unreadable-db');
    }
  },
  markDue(home, keys, { loadSqlite }) {
    withDatabase(path.join(home, 'agent.db'), { loadSqlite, readOnly: false }, (db) => {
      const past = Date.now() - 60 * MINUTE_MS;
      for (const entry of ompEntries(db)) {
        if (!keys.includes(entry.key)) continue;
        const data = JSON.parse(entry.value.data);
        data.expires = past;
        db.prepare('UPDATE auth_credentials SET data = ? WHERE id = ? AND provider = ?').run(JSON.stringify(data), entry.value.id, entry.value.provider);
      }
    });
  },
  apply(sourceHome, copyRead, { now, loadSqlite, key, requireFuture }) {
    // A row update in one transaction, never a replacement of the file: the owner's omp may hold the
    // database open, and every other row and column must stay as it is.
    return withDatabase(path.join(sourceHome, 'agent.db'), { loadSqlite, readOnly: false }, (db) => {
      const hasUpdatedAt = db.prepare('PRAGMA table_info(auth_credentials)').all().some((column) => column.name === 'updated_at');
      const applied = [];
      db.exec('BEGIN IMMEDIATE');
      try {
        const current = new Map(ompEntries(db).map((entry) => [entry.key, entry]));
        for (const entry of copyRead.entries) {
          if (key !== undefined && entry.key !== key) continue;
          const target = current.get(entry.key);
          if (!target && key !== undefined) throw new Error('entry-unidentified');
          if (!target || !isReplacement(entry, target, { now, requireFuture })) continue;
          if (hasUpdatedAt) {
            db.prepare('UPDATE auth_credentials SET data = ?, updated_at = ? WHERE id = ? AND provider = ?')
              .run(entry.value.data, entry.value.row.updated_at ?? null, entry.value.id, entry.value.provider);
          } else {
            db.prepare('UPDATE auth_credentials SET data = ? WHERE id = ? AND provider = ?').run(entry.value.data, entry.value.id, entry.value.provider);
          }
          applied.push(entry.key);
        }
        db.exec('COMMIT');
      } catch (err) {
        try { db.exec('ROLLBACK'); } catch { /* the transaction is already gone */ }
        throw err;
      }
      if (applied.length > 0) {
        try { db.exec('PRAGMA wal_checkpoint(PASSIVE)'); } catch { /* best effort */ }
      }
      return applied;
    });
  },
  stage(copyHome, stagingDir, { loadSqlite }) {
    const destination = path.join(stagingDir, 'agent.db');
    // SQLite opens the store and its log by path: each must be a plain file of the home before it does.
    ompAgentFilesCheck(copyHome);
    if (snapshotSqliteFile(path.join(copyHome, 'agent.db'), destination, { loadSqlite })) return;
    // No snapshot (the module is unavailable, or the file cannot be opened): the files as they are, write-ahead
    // log and rollback journal included. The pane's processes are already stopped, so nothing is writing to them.
    for (const suffix of ['', '-wal', '-journal']) {
      const from = path.join(copyHome, `agent.db${suffix}`);
      try {
        fs.statSync(from);
      } catch (err) {
        // Only a file that is not there is skipped; one that cannot be looked at fails the staging.
        if (err?.code === 'ENOENT' && suffix !== '') continue;
        throw new Error('stage-failed');
      }
      stageCopyFile(from, `${destination}${suffix}`);
    }
  },
};

// The omp store of a private home and every sidecar SQLite would open beside it (it maps and writes the
// shared-memory index even read-only): none may be a link, a pipe, a socket or a device, which SQLite
// would follow or block on. A directory or an unreadable file is left to the reads that follow, as before.
// Throws ENOTREGULAR for such an entry; a missing store throws ENOENT.
function ompAgentFilesCheck(home) {
  for (const name of ['agent.db', ...ompLayout.sidecars, 'agent.db-shm']) {
    let stat;
    try {
      stat = fs.lstatSync(path.join(home, name));
    } catch (err) {
      if (err?.code === 'ENOENT' && name !== 'agent.db') continue;
      throw err;
    }
    if (stat.isSymbolicLink() || stat.isFIFO() || stat.isSocket() || stat.isCharacterDevice() || stat.isBlockDevice()) {
      throw Object.assign(new Error(`not a plain file: ${name}`), { code: 'ENOTREGULAR' });
    }
  }
}

// Claude Code: a `.credentials.json` whose `claudeAiOauth` carries the access token, the refresh token and
// `expiresAt` (ms). It sits at `.credentials.json` when `CLAUDE_CONFIG_DIR` is the login home (the confined
// seat's store), and at `.claude/.credentials.json` when `HOME` is. Its tokens are opaque and name no account
// the provider signs, so a login renewed inside a private home is staged and kept for the owner, never applied
// (applyAgentCopies); a renewal fgOS makes itself in a scratch copy of the source is applied as for the other
// layouts.
// The life Claude Code's OAuth issues an access token for: its token endpoint answers `expires_in: 28800` (8 h).
// A renewal fgOS makes checks it (observedLifetimeShortfall), so a provider change is reported.
export const CLAUDE_TOKEN_LIFETIME_MS = 8 * 60 * MINUTE_MS;
function claudeLayoutAt(name, file) {
  const layout = {
    name,
    files: [file],
    // A copy holds the source's own refresh token, so a seat that refreshed inside its home would spend it.
    seatMustNotRefresh: true,
    // The whole life a freshly issued token has; the store keeps only `expiresAt`, no issue time, so the constant
    // is all there is.
    tokenLifetimeMs: CLAUDE_TOKEN_LIFETIME_MS,
    identity: () => null,
    read(home, { agent } = {}) {
      const parsed = readJsonFile(path.join(home, file), { agent });
      if (!parsed.ok) return parsed;
      const oauth = parsed.doc?.claudeAiOauth;
      if (!isObject(oauth) || !Number.isFinite(oauth.expiresAt)) return fail('unexpected-shape');
      const expiresMs = toMs(oauth.expiresAt);
      return { ok: true, entries: [{ key: 'claudeAiOauth', owner: null, expiresMs, dueMs: expiresMs, refresh: refreshOf(oauth), value: oauth }], doc: parsed.doc, raw: parsed.raw };
    },
    // Only the scratch copy's `expiresAt` moves into the past, so claude renews it before its call; the
    // refresh token is untouched.
    markDue(home) {
      const target = path.join(home, file);
      const parsed = readJsonFile(target);
      if (!parsed.ok) throw new Error(parsed.code);
      parsed.doc.claudeAiOauth.expiresAt = Date.now() - 60 * MINUTE_MS;
      fs.writeFileSync(target, serializeJson(parsed.doc, parsed.raw), { mode: 0o600 });
    },
    apply(sourceHome, copyRead, { now, requireFuture }) {
      const target = path.join(sourceHome, file);
      for (let attempt = 0; attempt < 3; attempt += 1) {
        const source = layout.read(sourceHome);
        if (!source.ok) throw new Error(source.code);
        const next = copyRead.entries[0];
        if (!next || !isReplacement(next, source.entries[0], { now, requireFuture })) return [];
        source.doc.claudeAiOauth = next.value;
        if (writeIfUnchanged(target, source.raw, serializeJson(source.doc, source.raw))) return ['claudeAiOauth'];
      }
      throw new Error('source-changing');
    },
    stage(copyHome, stagingDir) {
      const dir = path.dirname(file);
      if (dir !== '.') fs.mkdirSync(path.join(stagingDir, dir), { mode: 0o700 });
      stageCopyFile(path.join(copyHome, file), path.join(stagingDir, file));
    },
  };
  return layout;
}
const claudeConfigLayout = claudeLayoutAt('claude-config-credentials-json', '.credentials.json');
const claudeHomeLayout = claudeLayoutAt('claude-credentials-json', path.join('.claude', '.credentials.json'));

const LAYOUTS = Object.freeze({ [piLayout.name]: piLayout, [codexLayout.name]: codexLayout, [ompLayout.name]: ompLayout, [claudeConfigLayout.name]: claudeConfigLayout, [claudeHomeLayout.name]: claudeHomeLayout });

/** The layout name of a credential source (the same order the probe command uses), or null. */
export function credentialLayout(source) {
  if (source?.kind === 'codex-home') return codexLayout.name;
  if (source?.kind === 'home-files' && Array.isArray(source.files)) {
    if (source.files.includes('agent.db')) return ompLayout.name;
    if (source.files.includes('auth.json')) return piLayout.name;
    if (source.files.includes(claudeConfigLayout.files[0])) return claudeConfigLayout.name;
    if (source.files.includes(claudeHomeLayout.files[0])) return claudeHomeLayout.name;
  }
  return null;
}

/**
 * Why a seat may not start on a copy of this login, or null. A login whose layout must never refresh inside a
 * seat (`seatMustNotRefresh`: the copy carries the source's refresh token) needs more access-token life than the
 * seat's timeout; otherwise the CLI would refresh in the home and spend the source's token. Judged on the source
 * the copy is made from; unreadable is the copy step's business, not a refusal here. The caller passes the seat's
 * timeout (the default one when the request names none). Refresh-ahead widens its window by the seat's timeout, so
 * a login that cannot outlive the seat is renewed before this check; a refusal here means that renewal did not
 * happen, and `refreshAhead` (its `{status, reason}`) is appended so the reason is named. Names and numbers only,
 * never a token.
 */
export function loginLifeProblem(credentialSource, { timeoutMs, refreshAhead: renewal, now = Date.now() } = {}) {
  const layout = LAYOUTS[credentialLayout(credentialSource)];
  const home = expandCredentialHome(credentialSource?.home);
  if (!layout?.seatMustNotRefresh || !home || !Number.isFinite(timeoutMs)) return null;
  const read = layout.read(home);
  if (!read.ok) return null;
  const leftMs = Math.min(...read.entries.map((entry) => entry.expiresMs)) - now;
  if (leftMs >= timeoutMs) return null;
  const status = renewal?.status ? `; refresh-ahead: ${renewal.status}${renewal.reason ? ` ${renewal.reason}` : ''}` : '';
  return `login-expires-before-seat-timeout: the login has ${Math.max(0, Math.round(leftMs / 60000))} min of access-token life left and the seat may run ${Math.round(timeoutMs / 60000)} min, so the seat would refresh it inside its home${status}`;
}

/**
 * Read the expiry entries of a credential home. `{ok: true, entries: [{key, expiresMs, dueMs}]}` or
 * `{ok: false, code}` with a fixed code (`missing-file`, `unreadable-file`, `unreadable-json`, `unreadable-db`,
 * `unexpected-shape`, `sqlite-unavailable`, `unknown-layout`); values are never part of the result.
 */
export function readCredentialExpiry(layoutName, home, { loadSqlite = defaultLoadSqlite } = {}) {
  const layout = LAYOUTS[layoutName];
  if (!layout) return fail('unknown-layout');
  const read = layout.read(home, { loadSqlite });
  if (!read.ok) return read;
  return { ok: true, entries: read.entries.map(({ key, expiresMs, dueMs }) => ({ key, expiresMs, dueMs })) };
}

const earliestDue = (entries) => Math.min(...entries.map((entry) => entry.dueMs));

// The one entry that belongs to the dispatched fgOS provider: a store may hold logins of other providers
// (an abandoned one must not make every dispatch renew, and a renewal of another provider's entry would
// not give this dispatch a fresh login). An entry belongs when its owner (pi: the key, omp: the row's
// provider) is the provider id or starts with `<provider>-`; a Codex login has no owner because its store
// holds one provider only. Zero or several matches cannot be told apart.
function selectProviderEntry(entries, provider) {
  const matches = entries.filter((entry) => entry.owner === null || entry.owner === provider || entry.owner.startsWith(`${provider}-`));
  return matches.length === 1 ? { ok: true, entry: matches[0] } : fail('entry-unidentified');
}

// ---------------------------------------------------------------------------------------------------
// Apply
// ---------------------------------------------------------------------------------------------------

// Codes that say the copy itself is unusable (it can never be applied); every other failure code, and every
// failure to read the source, is a reason that may pass and leaves the copy where it is.
// `unreadable-file` is an operating-system read error and is deliberately absent: it may pass.
const COPY_UNUSABLE_CODES = new Set(['missing-file', 'unsafe-file', 'unreadable-json', 'unexpected-shape', 'unknown-layout']);
const SOURCE_SIDE_THROWS = new Set(['missing-file', 'unreadable-file', 'unreadable-json', 'unexpected-shape', 'unreadable-db', 'sqlite-unavailable', 'entry-unidentified']);

/**
 * Apply the entry of `copyHome` that is strictly newer than the source's and carries a different refresh
 * token. With `provider`, only that provider's entry is considered (see selectProviderEntry); without it,
 * every entry. `requireFuture` (default true) also demands an expiry still ahead, which is what a fresh
 * renewal result must satisfy; a copy staged earlier is applied with `requireFuture: false`. The caller
 * holds the account lock. Returns `{status, keys}` with `applied`, or `unchanged` when the source was read
 * and the copy is not newer; or `{status: 'unreadable', code}` when the copy itself is unusable; or
 * `{status: 'apply-deferred', code}` when the source could not be read, its entry could not be identified,
 * or the copy could not be read for a reason that may pass. Only `applied`, `unchanged` and `unreadable`
 * allow the caller to remove the copy; the source is untouched unless `applied`. Throws only when writing
 * the source itself fails.
 */
export function applyRenewedCredential({ layoutName, sourceHome, copyHome, provider, requireFuture = true, now = Date.now(), loadSqlite = defaultLoadSqlite }) {
  const layout = LAYOUTS[layoutName];
  if (!layout) return { status: 'unreadable', code: 'unknown-layout' };
  const copy = layout.read(copyHome, { loadSqlite });
  if (!copy.ok) return { status: COPY_UNUSABLE_CODES.has(copy.code) ? 'unreadable' : 'apply-deferred', code: copy.code };
  const source = layout.read(sourceHome, { loadSqlite });
  if (!source.ok) return { status: 'apply-deferred', code: source.code };
  let key;
  if (provider !== undefined) {
    const selected = selectProviderEntry(source.entries, provider);
    if (!selected.ok) return { status: 'apply-deferred', code: selected.code };
    key = selected.entry.key;
  }
  let keys;
  try {
    keys = layout.apply(sourceHome, copy, { now, loadSqlite, key, requireFuture });
  } catch (err) {
    // The source changed between the read above and the write: still a source-side reason, not a verdict
    // on the copy.
    if (SOURCE_SIDE_THROWS.has(err?.message)) return { status: 'apply-deferred', code: err.message };
    throw err;
  }
  return { status: keys.length > 0 ? 'applied' : 'unchanged', keys };
}

// Codes that prove a copy holds nothing usable: its store file is not there, its JSON is corrupt, or it
// parses to no usable entry. A read error or a database that cannot be opened may pass, so such a copy is
// not proven malformed.
const COPY_MALFORMED_CODES = new Set(['missing-file', 'unsafe-file', 'unreadable-json', 'unexpected-shape', 'unknown-layout']);

// Whether the copy holds a login newer than the source's: 'newer', 'not-newer' (the source was read and
// proves it, or the copy is proven malformed), or 'undetermined' when nothing proves it: the copy cannot
// be read for a reason that may pass, or the source cannot say (it cannot be read, or its entry cannot be
// identified and the copy holds a refresh token the source does not). Undetermined copies are staged
// rather than dropped.
// The non-empty sidecar files of a layout in `dir`, by name: `{found: [[name, bytes]], unreadable}`. A zero-byte
// file, or one that is not there (ENOENT), counts as absent; any other read error (permissions, I/O, a
// directory) means nothing can be said about it, and callers must not conclude anything from a copy like that.
function sidecarBytes(layout, dir, { agent = false } = {}) {
  const found = [];
  let unreadable = false;
  for (const name of layout.sidecars ?? []) {
    try {
      const file = path.join(dir, name);
      const bytes = agent ? readCopyBytes(file) : fs.readFileSync(file);
      if (bytes.length > 0) found.push([name, bytes]);
    } catch (err) {
      if (err?.code !== 'ENOENT') unreadable = true;
    }
  }
  return { found, unreadable };
}

function filesIdentical(layout, sourceHome, copyHome) {
  // A login renewed after the last checkpoint sits in the log or journal, not in the main file: a copy or a
  // source with one (or one that cannot be read) cannot be shown identical by its main file alone.
  const sides = [sidecarBytes(layout, copyHome, { agent: true }), sidecarBytes(layout, sourceHome)];
  if (sides.some((side) => side.unreadable || side.found.length > 0)) return false;
  try {
    return layout.files.every((name) => fs.readFileSync(path.join(sourceHome, name)).equals(readCopyBytes(path.join(copyHome, name))));
  } catch { return false; }
}

// A copy whose files are byte for byte the source's renewed nothing, whatever can or cannot be parsed, so
// it cannot be newer; any other copy that nothing can judge stays undetermined.
function copyIsNewer(args) {
  const verdict = judgeCopy(args);
  return verdict === 'undetermined' && filesIdentical(args.layout, args.sourceHome, args.copyHome) ? 'not-newer' : verdict;
}

function judgeCopy({ layout, provider, sourceHome, copyHome, now, loadSqlite }) {
  const copy = layout.read(copyHome, { loadSqlite, agent: true });
  if (!copy.ok) {
    if (COPY_MALFORMED_CODES.has(copy.code)) return 'not-newer';
    return 'undetermined';
  }
  const source = layout.read(sourceHome, { loadSqlite });
  if (!source.ok) return 'undetermined';
  const selected = selectProviderEntry(source.entries, provider);
  if (!selected.ok) {
    const held = new Set(source.entries.map((entry) => entry.refresh).filter((refresh) => refresh !== null));
    return copy.entries.some((entry) => entry.refresh !== null && !held.has(entry.refresh)) ? 'undetermined' : 'not-newer';
  }
  const next = copy.entries.find((entry) => entry.key === selected.entry.key);
  return next !== undefined && isReplacement(next, selected.entry, { now, requireFuture: false }) ? 'newer' : 'not-newer';
}

// ---------------------------------------------------------------------------------------------------
// Leftovers: copies renewed elsewhere and waiting for the account lock, and a scratch home a dead runner
// left behind. Both hold a login that may be the only good pair, so they are applied before anything else.
// ---------------------------------------------------------------------------------------------------

function listLeftovers(accountDir) {
  const found = [];
  let names = [];
  try { names = fs.readdirSync(accountDir); } catch { return found; }
  for (const name of names.filter((n) => n.startsWith(SCRATCH_PREFIX)).sort()) found.push(path.join(accountDir, name));
  const pendingDir = path.join(accountDir, PENDING_DIR);
  let pending = [];
  try { pending = fs.readdirSync(pendingDir); } catch { /* none */ }
  for (const name of pending.filter((n) => !n.startsWith('.')).sort()) found.push(path.join(pendingDir, name));
  return found;
}

const hasLeftovers = (accountDir) => listLeftovers(accountDir).length > 0;

// Only fgOS's own copies are applied without the probe gate: a scratch home and a pending copy renewInScratch
// named `<15 digits>-<8 hex>`. Every other pending copy (a write-back staged as `<ts>-agent-...`, or one an older
// release staged as `<ts>-<pid>-<hex>`) came from an agent's home and goes through applyAgentCopies.
const AGENT_ORIGIN = 'agent';
const HOST_COPY_NAME = /^\d{15}-[0-9a-f]{8}$/;
const isAgentCopy = (dir) => !path.basename(dir).startsWith(SCRATCH_PREFIX) && !HOST_COPY_NAME.test(path.basename(dir));
const pendingName = (at, origin) => `${String(at).padStart(15, '0')}-${origin ? `${origin}-` : ''}${crypto.randomBytes(4).toString('hex')}`;

/**
  * Login stores whose pending copies exceed MAX_PENDING_COPIES, `[{provider, accountId, store, count, storeDir,
  * stranded}]` (`store`: the CLI of a per-CLI store, null for an account's single store). Nothing is
  * dropped to get back under the limit unless it is a redundant duplicate, so an account can stay over it.
  * `stranded` is judged as in inspectRetainedCredentialCopies.
 */
export function inspectPendingCopiesOverLimit({ runtimeDir, inventory } = {}) {
  const found = [];
  for (const { provider, accountId, store, storeDir, stranded } of listCredentialStoreDirs(runtimeDir, inventory)) {
    let count = 0;
    try { count = fs.readdirSync(path.join(storeDir, PENDING_DIR)).filter((n) => !n.startsWith('.')).length; } catch { /* none */ }
    if (count > MAX_PENDING_COPIES) found.push({ provider, accountId, store, count, storeDir, stranded });
  }
  return found;
}

// ---------------------------------------------------------------------------------------------------
// Interrupted stagings: `pending/.tmp-<pid>-<id>` is a copy being staged. A crash before the rename leaves it
// behind, possibly part of a login, and the leftover listing skips hidden names, so nothing applies it. It is
// reported, and removed only when it is provably not needed.
//
// The writer stages without the account lock, so the process id in the name is not proof that the writer is
// gone (another host sharing the runtime directory, another pid namespace). Two guards stand in for it: a
// staging is touched only when it has not changed for STAGING_MIN_AGE_MS, and the sweep first claims it by
// renaming it to a name of its own. A writer that is still running then fails its own rename and keeps its
// private home; a sweep that loses the race leaves the staging alone.
// ---------------------------------------------------------------------------------------------------

const SWEEP_PREFIX = '.sweep-';
const STAGING_NAME = /^\.(?:tmp|sweep)-(\d+)-/;
/** A staging is a few file copies and syncs; one that has not changed for this long is not being written. */
export const STAGING_MIN_AGE_MS = 10 * 60 * 1000;

function listInterruptedStagings(storeDir) {
  const pendingDir = path.join(storeDir, PENDING_DIR);
  try {
    return fs.readdirSync(pendingDir).filter((n) => STAGING_NAME.test(n)).sort().map((n) => path.join(pendingDir, n));
  } catch { return []; }
}

// A staging whose writer is still running is being written, not left behind. The pid is in the name; one that
// cannot be read or looked up counts as alive, so an unclear case is kept.
function stagingWriterAlive(dir) {
  const pid = Number(STAGING_NAME.exec(path.basename(dir))?.[1]);
  if (!Number.isInteger(pid) || pid <= 0) return true;
  return resolveHolderLiveness({ pid }) !== 'dead';
}

// Whether a staging is old enough to be left behind: its own change time and that of what it holds.
function stagingAgeMs(dir, now) {
  try {
    const entries = fs.readdirSync(dir).map((n) => fs.lstatSync(path.join(dir, n)).mtimeMs);
    return now - Math.max(fs.lstatSync(dir).mtimeMs, ...entries);
  } catch { return -Infinity; }
}

// Digest of every file under `dir` (names and bytes), or null when anything cannot be read or is not a plain
// file. The shared-memory index (`-shm`) is left out: SQLite creates it inside any copy it opens and it
// carries no data, and neither does a temporary the durable-file crate left behind (`.durable-file-<pid>-<seq>.tmp`,
// a crash between its write and the wrapper's cleanup). In memory only.
const DURABLE_FILE_TEMP = /^\.durable-file-\d+-\d+\.tmp$/;
function treeDigest(dir) {
  const hash = crypto.createHash('sha256');
  const walk = (current) => {
    for (const entry of fs.readdirSync(current, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
      const full = path.join(current, entry.name);
      if (entry.isDirectory()) { if (!walk(full)) return false; continue; }
      if (!entry.isFile()) return false;
      if (entry.name.endsWith('-shm') || DURABLE_FILE_TEMP.test(entry.name)) continue;
      hash.update(path.relative(dir, full)).update('\u0000').update(fs.readFileSync(full)).update('\u0001');
    }
    return true;
  };
  try { return walk(dir) ? hash.digest('hex') : null; } catch { return null; }
}

// `{layoutName, sourceHome}` is what a store's source login is judged by. `resolveStore({provider, accountId,
// store})` returns it, `null` when the store cannot be judged, or `'stranded'` when the account's layout no
// longer reads that store (nothing there is touched). Without a resolver nothing is judged by the source.
function sweepOneStaging({ staging, kept, judge, tryLock, runtimeDir, provider, accountId, now, loadSqlite }) {
  const original = staging;
  const claimed = path.join(path.dirname(staging), `${SWEEP_PREFIX}${process.pid}-${crypto.randomBytes(4).toString('hex')}`);
  try { fs.renameSync(staging, claimed); } catch { return 'kept'; }
  const restore = () => { try { fs.renameSync(claimed, original); } catch { /* stays under the sweep's own name, still reported */ } return 'kept'; };
  let removable = false;
  try {
    if (fs.lstatSync(claimed).isDirectory() && fs.readdirSync(claimed).length === 0) removable = true;
    if (!removable) {
      const digest = treeDigest(claimed);
      if (digest !== null && kept().has(digest)) removable = true;
    }
    if (!removable && judge) {
      // The source's verdict is read under the account lock, like every other judgement of a copy against it.
      const lock = tryLock({ runtimeDir, provider, accountId });
      if (lock) {
        try { removable = judgeCopy({ layout: LAYOUTS[judge.layoutName], provider, sourceHome: judge.sourceHome, copyHome: claimed, now, loadSqlite }) === 'not-newer'; }
        catch { removable = false; } finally { try { lock.release(); } catch { /* nothing held */ } }
      }
    }
  } catch { removable = false; }
  if (!removable) return restore();
  try { fs.rmSync(claimed, { recursive: true, force: true }); return 'removed'; } catch { return restore(); }
}

/**
 * Remove the interrupted stagings that are provably not needed. A staging is considered only when its writer
 * is gone and it has not changed for STAGING_MIN_AGE_MS; it is claimed by rename first. It goes when it is
 * empty, or has the same files as a copy the store already keeps in `pending/` or `torn/` (the shared-memory
 * index aside), or, under the account lock, the account's source login proves it is not newer or it is
 * malformed. Anything else stays for hand recovery. A store the account's layout no longer reads is never
 * touched. Counts only; no names, no values.
 */
export function sweepInterruptedStagings({ runtimeDir, resolveStore, now = Date.now(), minAgeMs = STAGING_MIN_AGE_MS, tryLock = tryAcquireAccountLock, loadSqlite = defaultLoadSqlite } = {}) {
  const result = { removed: 0, kept: 0 };
  const root = path.join(runtimeDir, 'account-locks');
  const subdirs = (dir) => {
    try { return fs.readdirSync(dir, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => e.name); } catch { return []; }
  };
  for (const provider of subdirs(root)) {
    for (const accountId of subdirs(path.join(root, provider))) {
      const accountDir = path.join(root, provider, accountId);
      const stores = [{ store: null, dir: accountDir }, ...subdirs(path.join(accountDir, 'stores')).map((cli) => ({ store: cli, dir: path.join(accountDir, 'stores', cli) }))];
      for (const { store, dir: storeDir } of stores) {
        const stagings = listInterruptedStagings(storeDir);
        if (stagings.length === 0) continue;
        const resolved = resolveStore ? resolveStore({ provider, accountId, store }) : null;
        if (resolved === 'stranded') continue;
        let keptDigests = null;
        const kept = () => {
          if (keptDigests !== null) return keptDigests;
          keptDigests = new Set();
          for (const sub of [PENDING_DIR, TORN_DIR]) {
            let names = [];
            try { names = fs.readdirSync(path.join(storeDir, sub)).filter((n) => !n.startsWith('.')); } catch { /* none */ }
            for (const n of names) { const d = treeDigest(path.join(storeDir, sub, n)); if (d !== null) keptDigests.add(d); }
          }
          return keptDigests;
        };
        for (const staging of stagings) {
          if (stagingWriterAlive(staging) || stagingAgeMs(staging, now) < minAgeMs) continue;
          const outcome = sweepOneStaging({ staging, kept, judge: resolved, tryLock, runtimeDir, provider, accountId, now, loadSqlite });
          if (outcome === 'removed') result.removed += 1; else result.kept += 1;
        }
      }
    }
  }
  return result;
}

/**
 * Login copies an account is holding for its next renewal: staged `pending/` copies (their name starts
 * with the staging time) and scratch homes a dead runner left (age by modification time). Read-only;
 * names, kinds and ages only. Only copies at least `minAgeMs` old are listed: a younger one is simply
 * waiting for the next renewal.
 *
 * With the provider account `inventory`, each copy also says whether it is `stranded`: it sits in a store
 * directory the account's current layout never reads (the account root after the account moved to one
 * store per CLI, `stores/<cli>` after it went back to one store or dropped that CLI, or an account the
 * inventory no longer lists), so no dispatch will ever apply it, and it is listed at any age. `storeDir`
 * names that directory. Without an inventory nothing is judged stranded.
 */
export function inspectRetainedCredentialCopies({ runtimeDir, now = Date.now(), minAgeMs = 0, inventory } = {}) {
  const found = [];
  const tornIn = (dir) => { try { return fs.readdirSync(path.join(dir, TORN_DIR)).filter((n) => !n.startsWith('.')).map((n) => path.join(dir, TORN_DIR, n)); } catch { return []; } };
  for (const { provider, accountId, storeDir, stranded } of listCredentialStoreDirs(runtimeDir, inventory)) {
    const interrupted = listInterruptedStagings(storeDir).filter((d) => !stagingWriterAlive(d) && stagingAgeMs(d, now) >= STAGING_MIN_AGE_MS);
    for (const dir of [...listLeftovers(storeDir), ...tornIn(storeDir), ...interrupted]) {
      const name = path.basename(dir);
      const staged = /^(\d{15})-/.exec(name);
      let at;
      if (staged) at = Number(staged[1]);
      else { try { at = fs.statSync(dir).mtimeMs; } catch { continue; } }
      const ageMs = now - at;
      const torn = path.basename(path.dirname(dir)) === TORN_DIR;
      const staging = STAGING_NAME.test(name);
      // An agent's copy set aside under torn/ after renewals that returned nothing is its own kind.
      const kind = torn ? (name.includes(`-${AGENT_ORIGIN}-`) ? 'set-aside' : 'torn') : staging ? 'staging' : isAgentCopy(dir) ? 'agent' : staged ? 'pending' : 'scratch';
      if (ageMs >= minAgeMs || torn || staging || stranded) found.push({ provider, accountId, kind, ageMs, storeDir, stranded });
    }
  }
  return found;
}

// Every store directory under the runtime's account locks: the account directory, and `stores/<cli>` under
// it for an account that keeps one store per CLI. With an inventory each says whether the account's current
// layout reads it (`stranded: false`) or never does (`stranded: true`); without one nothing is stranded.
function listCredentialStoreDirs(runtimeDir, inventory) {
  const found = [];
  const root = path.join(runtimeDir, 'account-locks');
  const subdirs = (dir) => {
    try { return fs.readdirSync(dir, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => e.name); } catch { return []; }
  };
  for (const provider of subdirs(root)) {
    for (const accountId of subdirs(path.join(root, provider))) {
      const accountDir = path.join(root, provider, accountId);
      const storeDirs = [{ store: null, dir: accountDir }, ...subdirs(path.join(accountDir, 'stores')).map((cli) => ({ store: cli, dir: path.join(accountDir, 'stores', cli) }))];
      const readStoreDirs = inventory === undefined ? null : layoutStoreDirs(accountDir, inventoryAccount(inventory, provider, accountId));
      for (const { store, dir: storeDir } of storeDirs) found.push({ provider, accountId, store, storeDir, stranded: readStoreDirs !== null && !readStoreDirs.has(storeDir) });
    }
  }
  return found;
}

// An inventory account by its own keys only: an id such as "constructor" never resolves to a built-in.
export function inventoryAccount(inventory, provider, accountId) {
  const accounts = inventory && Object.hasOwn(inventory, provider) ? inventory[provider]?.accounts : null;
  return accounts && Object.hasOwn(accounts, accountId) ? accounts[accountId] : null;
}

// The store directories a dispatch reads for an inventory account: the account directory for one store,
// `stores/<cli>` for each declared CLI otherwise; none for an account the inventory does not list.
function layoutStoreDirs(accountDir, account) {
  if (!account) return new Set();
  if (account.credentialSources) return new Set(Object.keys(account.credentialSources).map((cli) => path.join(accountDir, 'stores', cli)));
  return new Set([accountDir]);
}

function syncPath(target) {
  const fd = fs.openSync(target, 'r');
  try { fs.fsyncSync(fd); } finally { fs.closeSync(fd); }
}

function syncTree(dir) {
  for (const name of fs.readdirSync(dir)) syncPath(path.join(dir, name));
  syncPath(dir);
}

/**
 * An in-memory fingerprint of the logins a copy holds (entry key, refresh token, expiry), or null when the
 * copy cannot be read. Two copies with the same fingerprint carry the same logins, so one of them is
 * redundant. Never written anywhere and never printed.
 */
function copyFingerprint(layout, dir, loadSqlite) {
  const read = layout.read(dir, { loadSqlite });
  if (!read.ok) return rawFingerprint(layout, dir);
  const parts = read.entries.map((entry) => `${entry.key}\u0000${entry.refresh ?? ''}\u0000${entry.expiresMs}`).sort();
  return crypto.createHash('sha256').update(parts.join('\u0001')).digest('hex');
}

// A copy that cannot be parsed (no `node:sqlite`, a database that will not open) is compared by the bytes of
// its store files; null when a file is missing. In memory only.
function rawFingerprint(layout, dir) {
  try {
    const hash = crypto.createHash('sha256');
    for (const name of layout.files) hash.update(name).update('\u0000').update(fs.readFileSync(path.join(dir, name))).update('\u0001');
    const sidecars = sidecarBytes(layout, dir);
    if (sidecars.unreadable) return null;
    for (const [name, bytes] of sidecars.found) hash.update(name).update('\u0000').update(bytes).update('\u0001');
    return `raw:${hash.digest('hex')}`;
  } catch { return null; }
}

/**
 * Keep the pending copies of an account within MAX_PENDING_COPIES by dropping redundant ones only: a copy
 * whose logins are identical to those of another pending copy (the newest of each identical group stays).
 * Called under the account lock after the pending copies were applied, so what is still here is what the
 * source could not judge. When the limit is still exceeded afterwards nothing is removed: a copy that may
 * hold the only valid login is never dropped to make room, and `fgos doctor` reports the account. One
 * stderr line with the count; never a path or a value.
 */
function capPendingCopies(accountDir, layout, loadSqlite) {
  const pendingDir = path.join(accountDir, PENDING_DIR);
  let names;
  try { names = fs.readdirSync(pendingDir).filter((n) => !n.startsWith('.')).sort(); } catch { return; }
  let surplus = names.length - MAX_PENDING_COPIES;
  if (surplus <= 0) return;
  const seen = new Set();
  const redundant = [];
  for (const name of [...names].reverse()) {
    const fingerprint = copyFingerprint(layout, path.join(pendingDir, name), loadSqlite);
    if (fingerprint === null) continue;
    if (seen.has(fingerprint)) redundant.push(name); else seen.add(fingerprint);
  }
  let dropped = 0;
  for (const name of redundant.reverse()) {
    if (surplus <= 0) break;
    try { fs.rmSync(path.join(pendingDir, name), { recursive: true, force: true }); dropped += 1; surplus -= 1; } catch { /* the next cap retries */ }
  }
  if (dropped > 0) process.stderr.write(`fgos: credential-pending-dropped (${dropped})\n`);
}

/**
 * Apply (see applyRenewedCredential, without the future-expiry rule) and remove every leftover fgOS renewed
 * itself that the source proves is not newer or that is unusable itself. A leftover is kept when the source
 * could not answer (unreadable, entry unidentified, busy, SQLite unavailable). A copy of agent origin is left to
 * applyAgentCopies. Returns `[{dir, status}]`.
 */
function applyLeftovers({ accountDir, layoutName, provider, sourceHome, now, loadSqlite }) {
  const outcomes = [];
  for (const dir of listLeftovers(accountDir).filter((d) => !isAgentCopy(d))) {
    let keep = false;
    let status;
    try {
      status = applyRenewedCredential({ layoutName, sourceHome, copyHome: dir, provider, requireFuture: false, now, loadSqlite }).status;
      keep = status === 'apply-deferred';
    } catch {
      keep = true;
      status = 'failed';
    }
    outcomes.push({ dir, status });
    if (!keep) {
      try { fs.rmSync(dir, { recursive: true, force: true }); } catch { /* retried by the next holder */ }
    }
  }
  capPendingCopies(accountDir, LAYOUTS[layoutName], loadSqlite);
  return outcomes;
}

// ---------------------------------------------------------------------------------------------------
// Cooldown
// ---------------------------------------------------------------------------------------------------

function inCooldown(accountDir, cooldownMs, now) {
  const parsed = readJsonFile(path.join(accountDir, COOLDOWN_FILE));
  const failedAt = parsed.ok ? Date.parse(parsed.doc?.failedAt ?? '') : NaN;
  return Number.isFinite(failedAt) && now - failedAt < cooldownMs;
}

function recordFailure(accountDir, reason, now) {
  try {
    writeFileAtomic(path.join(accountDir, COOLDOWN_FILE), `${JSON.stringify({ failedAt: new Date(now).toISOString(), reason })}\n`);
  } catch { /* a missing cooldown only means an earlier retry */ }
}

function clearFailure(accountDir) {
  try { fs.rmSync(path.join(accountDir, COOLDOWN_FILE), { force: true }); } catch { /* nothing to clear */ }
}

// ---------------------------------------------------------------------------------------------------
// Copies of agent origin: the probe gate
// ---------------------------------------------------------------------------------------------------

/**
 * Whether the copy's login is the source's account by the provider-signed claim of each (the layout's
 * `identity` of the dispatched provider's entry): true or false, null when either names none.
 */
function sameAccount({ layout, provider, sourceHome, copyHome, loadSqlite }) {
  const source = layout.read(sourceHome, { loadSqlite });
  const copy = layout.read(copyHome, { loadSqlite, agent: true });
  if (!source.ok || !copy.ok) return null;
  const selected = selectProviderEntry(source.entries, provider);
  const next = selected.ok ? copy.entries.find((entry) => entry.key === selected.entry.key) : undefined;
  const want = selected.ok ? layout.identity(selected.entry) : null;
  const got = next ? layout.identity(next) : null;
  return want === null || got === null ? null : want === got;
}

const dropCopy = (dir) => { try { fs.rmSync(dir, { recursive: true, force: true }); } catch { /* the next holder retries */ } };

// Calls an agent's copy gets before it is set aside; the count is kept inside the copy's own directory.
const AGENT_COPY_TRIES = 2;
const TRIES_FILE = '.gate-tries';
function countAgentTry(dir) {
  const file = path.join(dir, TRIES_FILE);
  let tries = 0;
  try { tries = Number.parseInt(fs.readFileSync(file, 'utf8'), 10) || 0; } catch { /* first call */ }
  try { fs.writeFileSync(file, String(tries + 1), { mode: 0o600 }); } catch { return AGENT_COPY_TRIES; }
  return tries + 1;
}
function moveToTorn(accountDir, dir, at) {
  try {
    fs.mkdirSync(path.join(accountDir, TORN_DIR), { recursive: true, mode: 0o700 });
    fs.renameSync(dir, path.join(accountDir, TORN_DIR, pendingName(at, AGENT_ORIGIN)));
  } catch { dropCopy(dir); }
}
const refuseCopy = (dir) => { dropCopy(dir); process.stderr.write('fgos: credential-copy-refused (account-mismatch)\n'); };

// Written into a copy just before the CLI may redeem its refresh token, and removed when the call renewed nothing.
// A holder of the account lock that finds it was preceded by a runner that died during the call: the token is
// spent (redeeming it again could make the provider revoke the renewed pair too), and the renewed pair, if any,
// is in that runner's `.tmp-` staging, which the interrupted-staging sweep and doctor report.
const SPENT_FILE = '.gate-spent';

// What the probe CLI is given of a copy: its login file alone, and for omp a fresh database that holds only the
// `auth_credentials` rows (column names quoted, values bound), never the agent's other tables or settings.
function isolateLogin(layout, from, to, { loadSqlite }) {
  fs.mkdirSync(to, { mode: 0o700 });
  if (layout !== ompLayout) {
    for (const name of layout.files) {
      fs.mkdirSync(path.dirname(path.join(to, name)), { recursive: true, mode: 0o700 });
      fs.writeFileSync(path.join(to, name), readCopyBytes(path.join(from, name)), { mode: 0o600, flag: 'wx' });
    }
    return;
  }
  const { columns, rows } = withDatabase(path.join(from, 'agent.db'), { loadSqlite, readOnly: true }, (db) => ({
    columns: db.prepare('PRAGMA table_info(auth_credentials)').all().map((column) => String(column.name)),
    rows: db.prepare('SELECT * FROM auth_credentials').all(),
  }));
  const quote = (name) => `"${name.replace(/"/g, '""')}"`;
  withDatabase(path.join(to, 'agent.db'), { loadSqlite, readOnly: false }, (db) => {
    db.exec(`CREATE TABLE auth_credentials (${columns.map((name) => (name === 'id' ? '"id" INTEGER PRIMARY KEY' : quote(name))).join(', ')})`);
    const insert = db.prepare(`INSERT INTO auth_credentials (${columns.map(quote).join(', ')}) VALUES (${columns.map(() => '?').join(', ')})`);
    for (const row of rows) insert.run(...columns.map((name) => row[name] ?? null));
  });
  fs.chmodSync(path.join(to, 'agent.db'), 0o600);
}

/**
 * Apply the copies staged from agents' private homes, under the account lock the caller holds. A copy the source
 * proves no newer goes; one whose token names another account goes unapplied (`credential-copy-refused`); one
 * that names no account, or that the source cannot judge, stays for the owner. Any other copy is proven by a
 * renewal: an isolated copy of its login is marked due and the credential probe runs on it (credentialProbeCommand,
 * scratch cwd, minimal env), so the CLI redeems the copy's own refresh token. Only when that returns a new pair
 * whose token names the leased account is the renewed pair applied; a pair of another account is dropped, and a
 * copy whose calls renew nothing is set aside under torn/ after AGENT_COPY_TRIES calls, never cooling the account.
 */
async function applyAgentCopies({ accountDir, layout, layoutName, provider, credentialSource, home, lock, probeTimeoutMs, cooldownMs, spawnFn, env, loadSqlite, now }) {
  for (const dir of listLeftovers(accountDir).filter(isAgentCopy)) {
    if (fs.existsSync(path.join(dir, SPENT_FILE))) {
      dropCopy(dir);
      process.stderr.write('fgos: credential-copy-dropped (spent by a renewal that did not finish)\n');
      continue;
    }
    const verdict = judgeCopy({ layout, provider, sourceHome: home, copyHome: dir, now: now(), loadSqlite });
    if (verdict === 'not-newer') { dropCopy(dir); continue; }
    if (verdict !== 'newer') continue;
    const claimed = sameAccount({ layout, provider, sourceHome: home, copyHome: dir, loadSqlite });
    if (claimed === false) { refuseCopy(dir); continue; }
    if (claimed === null || inCooldown(accountDir, cooldownMs, now())) continue;
    // A staging name under pending/: a runner killed after the CLI spent the copy's refresh token leaves the renewed
    // pair where sweepInterruptedStagings and doctor find it.
    const probeHome = path.join(accountDir, PENDING_DIR, `.tmp-${process.pid}-${crypto.randomBytes(4).toString('hex')}`);
    let called = false;
    try {
      const source = layout.read(home, { loadSqlite });
      const key = selectProviderEntry(source.entries, provider).entry.key;
      const refreshIn = (dirPath) => layout.read(dirPath, { loadSqlite, agent: true }).entries?.find((entry) => entry.key === key)?.refresh ?? null;
      isolateLogin(layout, dir, probeHome, { loadSqlite });
      const spent = refreshIn(probeHome);
      layout.markDue(probeHome, [key], { loadSqlite });
      // Only the renewal is wanted: the call is given no tools.
      const plan = withKillTimeout(credentialProbeCommand({ ...credentialSource, home: probeHome }, { noTools: true }), probeTimeoutMs, env);
      fs.writeFileSync(path.join(dir, SPENT_FILE), '', { mode: 0o600 });
      called = true;
      if (plan) await runCredentialProbe(plan, { spawnFn: spawnFn ?? lock.spawnHolding, timeoutMs: probeTimeoutMs, env });
      const renewed = refreshIn(probeHome);
      if (renewed === null || renewed === spent) {
        fs.rmSync(path.join(dir, SPENT_FILE), { force: true });
        // Never the account's cooldown: an agent's copy must not stop the account's own renewal. After
        // AGENT_COPY_TRIES calls that renew nothing it goes to torn/, for the owner, and is not called again.
        if (countAgentTry(dir) >= AGENT_COPY_TRIES) moveToTorn(accountDir, dir, now());
        continue;
      }
      // The copy's refresh token is spent now: the renewed pair is all that is left of it.
      const proven = sameAccount({ layout, provider, sourceHome: home, copyHome: probeHome, loadSqlite });
      if (proven === false) { refuseCopy(dir); continue; }
      let status = 'apply-deferred';
      if (proven === true) {
        try { status = applyRenewedCredential({ layoutName, sourceHome: home, copyHome: probeHome, provider, requireFuture: true, now: now(), loadSqlite }).status; } catch { /* kept below */ }
      }
      if (status === 'apply-deferred') fs.renameSync(probeHome, path.join(accountDir, PENDING_DIR, pendingName(now(), proven === true ? null : AGENT_ORIGIN)));
      dropCopy(dir);
    } catch {
      // Before the call a copy that cannot be prepared counts as a try like one that renews nothing; after it, the
      // spent mark stays and the next holder drops the copy.
      if (!called && countAgentTry(dir) >= AGENT_COPY_TRIES) moveToTorn(accountDir, dir, now());
    } finally { dropCopy(probeHome); }
  }
}

/**
 * Take the newest valid login a seat that still runs holds for this store, under the account lock the caller holds.
 * A seat renews inside its private home with the store's single-use refresh token, so until its home is finalized
 * the store holds a spent pair and only that home holds a good one. `homes` are the live seat homes the host records
 * name for this store (never found by looking inside a home). A candidate counts only when it is newer than the
 * store's entry (strictly later expiry, another refresh token), its access token is still ahead and it names no
 * other account. The newest is proven before it is installed: the probe runs on an isolated copy of its login, given
 * no tools, and only a call that succeeds, or that renewed the copy, installs the copy through the store's
 * compare-before-write apply. A call that renewed the copy but cannot be applied yet leaves it among the pending
 * copies. Never cools the account. Returns whether the store now holds the seat's login.
 */
async function takeLiveSeatLogin({ accountDir, layout, layoutName, provider, credentialSource, home, homes, lock, probeTimeoutMs, spawnFn, env, loadSqlite, now }) {
  const source = layout.read(home, { loadSqlite });
  const selected = source.ok ? selectProviderEntry(source.entries, provider) : null;
  if (!selected?.ok) return false;
  const key = selected.entry.key;
  const entryIn = (dir) => {
    const read = layout.read(dir, { loadSqlite, agent: true });
    return read.ok ? read.entries.find((entry) => entry.key === key) ?? null : null;
  };
  let best = null;
  for (const dir of homes) {
    try {
      const entry = entryIn(dir);
      // A login near its own expiry is left to its seat, which renews it; the next refresh-ahead takes the newer pair.
      if (!entry || !(entry.expiresMs - now() > probeTimeoutMs + LIVE_SEAT_LIFE_MARGIN_MS)) continue;
      if (judgeCopy({ layout, provider, sourceHome: home, copyHome: dir, now: now(), loadSqlite }) !== 'newer') continue;
      if (sameAccount({ layout, provider, sourceHome: home, copyHome: dir, loadSqlite }) === false) continue;
      if (!best || entry.expiresMs > best.expiresMs) best = { dir, expiresMs: entry.expiresMs };
    } catch { /* a home that cannot be read is no candidate */ }
  }
  if (!best) return false;
  // A staging name under pending/: a runner killed during the call leaves the copy where the sweep finds it.
  const probeHome = path.join(accountDir, PENDING_DIR, `.tmp-${process.pid}-${crypto.randomBytes(4).toString('hex')}`);
  try {
    fs.mkdirSync(path.dirname(probeHome), { recursive: true, mode: 0o700 });
    isolateLogin(layout, best.dir, probeHome, { loadSqlite });
    const taken = entryIn(probeHome)?.refresh ?? null;
    const plan = withKillTimeout(credentialProbeCommand({ ...credentialSource, home: probeHome }, { noTools: true }), probeTimeoutMs, env);
    if (!plan) return false;
    const probe = await runCredentialProbe(plan, { spawnFn: spawnFn ?? lock.spawnHolding, timeoutMs: probeTimeoutMs, env });
    const renewed = (entryIn(probeHome)?.refresh ?? null) !== taken;
    if (!probe.ok && !renewed) return false;
    const applied = applyRenewedCredential({ layoutName, sourceHome: home, copyHome: probeHome, provider, requireFuture: true, now: now(), loadSqlite });
    if (applied.status === 'apply-deferred' && renewed) {
      fs.renameSync(probeHome, path.join(accountDir, PENDING_DIR, pendingName(now())));
      return false;
    }
    if (applied.status !== 'applied') return false;
    clearFailure(accountDir);
    return true;
  } catch {
    return false;
  } finally { dropCopy(probeHome); }
}

// A refresh token as a digest, so two stores are compared without holding the value side by side; never printed.
const refreshDigest = (refresh) => (refresh === null || refresh === undefined ? null : crypto.createHash('sha256').update(refresh).digest('hex'));

// Whether a running seat still holds the store's own refresh token for `key`: every seat starts on the store's pair,
// and the token is single use, so a renewal here would leave that seat with a spent token at its next refresh.
function liveSeatSharesRefresh({ layout, homes, key, refresh, loadSqlite }) {
  const own = refreshDigest(refresh);
  if (own === null) return false;
  return homes.some((dir) => {
    try {
      const read = layout.read(dir, { loadSqlite, agent: true });
      return read.ok && refreshDigest(read.entries.find((entry) => entry.key === key)?.refresh) === own;
    } catch { return false; }
  });
}

// ---------------------------------------------------------------------------------------------------
// Refresh-ahead
// ---------------------------------------------------------------------------------------------------

// Access-token life a renewed login needs beyond the seat's timeout and one renewal call.
const SEAT_RENEWAL_MARGIN_MS = 10 * 60 * 1000;

/**
 * Renew the login of `credentialSource` once, in an fgOS-held scratch copy, when it is closer to expiry
 * than the window: `thresholdMs`, widened for a seat that may run `seatTimeoutMs` to that timeout plus one call
 * and a margin, so a login that cannot outlive the seat is renewed before the seat's life check; apply the renewed entry to the real store.
 * A seat that even a freshly issued token could not cover (its timeout plus one call reaches the layout's
 * `tokenLifetimeMs`; the window's margin is not part of that cutoff) is not renewed for
 * (`seat-longer-than-token-lifetime`), and the life check refuses it once, naming that. Never throws and never returns a value
 * of a credential: `{status: 'fresh'|'renewed'|'failed'|'cooldown'|'skipped', reason}`. `liveSeatHomes(target)`
 * names the private homes of seats still running on this store; the newest valid login one of them renewed is
 * taken first (takeLiveSeatLogin), so a store whose refresh token a running seat already spent is not renewed with it;
 * while a running seat still shares the store's refresh token nothing is renewed (`live-seat-owns-renewal`).
 */
export async function refreshAhead({
  provider,
  accountId,
  credentialSource,
  runtimeDir,
  probeTimeoutMs = DEFAULT_CREDENTIAL_PROBE_TIMEOUT_MS,
  thresholdMs = defaultRefreshAheadThresholdMs(probeTimeoutMs),
  seatTimeoutMs,
  cooldownMs = DEFAULT_RENEWAL_COOLDOWN_MS,
  lockWaitMs = probeTimeoutMs + LOCK_MARGIN_MS,
  spawnFn,
  env,
  loadSqlite = defaultLoadSqlite,
  now = Date.now,
  liveSeatHomes = () => [],
} = {}) {
  try {
    const layoutName = credentialLayout(credentialSource);
    const home = expandCredentialHome(credentialSource?.home);
    // The copies of this store wait in its own directory: a per-CLI store of an account is kept apart from
    // the account's other stores; the account lock below stays one per account.
    const accountDir = credentialStoreDir(runtimeDir, provider, accountId, credentialSource?.cli ?? null);
    if (!layoutName || !home || !accountDir) return { status: 'skipped', reason: 'unsupported-layout' };
    const layout = LAYOUTS[layoutName];

    // Only the dispatched provider's entry counts, both for the window and for "was it renewed".
    const entryOf = (read) => selectProviderEntry(read.entries, provider);
    const hasSeat = Number.isFinite(seatTimeoutMs);
    const windowMs = hasSeat ? Math.max(thresholdMs, seatTimeoutMs + probeTimeoutMs + SEAT_RENEWAL_MARGIN_MS) : thresholdMs;
    // A seat that even a token issued at the end of one renewal call could not cover: renewing cannot admit it.
    const seatOutlivesAnyToken = hasSeat && Number.isFinite(layout.tokenLifetimeMs) && seatTimeoutMs + probeTimeoutMs >= layout.tokenLifetimeMs;
    const inWindow = (entry) => entry.dueMs - now() < windowMs;
    const before = layout.read(home, { loadSqlite });
    if (!before.ok) return { status: 'skipped', reason: before.code };
    const beforeEntry = entryOf(before);
    if (!beforeEntry.ok) {
      // Nothing is renewed here, but a copy kept earlier may be identifiable by now.
      if (hasLeftovers(accountDir)) {
        let held;
        try { held = await acquireAccountLock({ runtimeDir, provider, accountId, waitMs: lockWaitMs }); } catch { held = null; }
        if (held) {
          try {
            applyLeftovers({ accountDir, layoutName, provider, sourceHome: home, now: now(), loadSqlite });
          } finally {
            try { held.release(); } catch { /* a release problem must not fail the dispatch */ }
          }
        }
      }
      return { status: 'skipped', reason: beforeEntry.code };
    }
    // A copy renewed in a pane may hold the only good pair even while the source still looks fresh.
    if (!inWindow(beforeEntry.entry) && !hasLeftovers(accountDir)) return { status: 'fresh', reason: 'outside-window' };

    let lock;
    try {
      lock = await acquireAccountLock({ runtimeDir, provider, accountId, waitMs: lockWaitMs });
    } catch {
      return { status: 'skipped', reason: 'lock-busy' };
    }
    try {
      let homes = [];
      try { homes = liveSeatHomes(credentialWriteBackTarget({ provider, accountId, credentialSource, runtimeDir })) ?? []; } catch { /* no seat home is found */ }
      const taken = homes.length > 0
        && await takeLiveSeatLogin({ accountDir, layout, layoutName, provider, credentialSource, home, homes, lock, probeTimeoutMs, spawnFn, env, loadSqlite, now });
      await applyAgentCopies({ accountDir, layout, layoutName, provider, credentialSource, home, lock, probeTimeoutMs, cooldownMs, spawnFn, env, loadSqlite, now });
      applyLeftovers({ accountDir, layoutName, provider, sourceHome: home, now: now(), loadSqlite });
      const source = layout.read(home, { loadSqlite });
      if (!source.ok) return { status: 'skipped', reason: source.code };
      const entry = entryOf(source);
      if (!entry.ok) return { status: 'skipped', reason: entry.code };
      if (!inWindow(entry.entry)) return taken ? { status: 'renewed', reason: 'live-seat' } : { status: 'fresh', reason: 'outside-window' };
      // A running seat that shares the store's refresh token owns its renewal: the next refresh-ahead after the seat
      // renewed takes its newer pair (takeLiveSeatLogin).
      if (liveSeatSharesRefresh({ layout, homes, key: entry.entry.key, refresh: entry.entry.refresh, loadSqlite })) {
        return { status: 'skipped', reason: 'live-seat-owns-renewal' };
      }
      // A renewal could not make this seat's life check pass, and every start would spend another one.
      if (seatOutlivesAnyToken) return { status: 'skipped', reason: 'seat-longer-than-token-lifetime' };
      if (inCooldown(accountDir, cooldownMs, now())) return { status: 'cooldown', reason: 'recent-failure' };
      return await renewInScratch({
        layout, layoutName, provider, credentialSource, home, accountDir, key: entry.entry.key, lock, probeTimeoutMs, spawnFn, env, loadSqlite, now,
      });
    } finally {
      try { lock.release(); } catch { /* a release problem must not fail the dispatch */ }
    }
  } catch {
    return { status: 'failed', reason: 'unexpected-error' };
  }
}

/**
 * The life a token renewed at `renewedAtMs` was observed to get (`expiresMs - renewedAtMs`), when it is shorter
 * than the layout's `tokenLifetimeMs`, else null: the provider then issues shorter tokens than the seat check
 * assumes, and the check would admit seats their token cannot cover. Counted from the renewal's start, so a slow
 * call never makes a true lifetime look short.
 */
export function observedLifetimeShortfall(layoutName, expiresMs, renewedAtMs) {
  const lifetime = LAYOUTS[layoutName]?.tokenLifetimeMs;
  const observed = expiresMs - renewedAtMs;
  return Number.isFinite(lifetime) && Number.isFinite(observed) && observed < lifetime ? observed : null;
}

let lifetimeShortfallReported = false;

// Says once per process, numbers only, when a renewal fgOS made got a shorter token than the layout's assumed
// lifetime, so a provider change cannot quietly make the seat check admit seats their token cannot cover.
function reportLifetimeShortfall({ layout, layoutName, provider, home, renewedAt, loadSqlite }) {
  if (lifetimeShortfallReported) return;
  const read = layout.read(home, { loadSqlite });
  const entry = read.ok ? selectProviderEntry(read.entries, provider) : null;
  const observed = entry?.ok ? observedLifetimeShortfall(layoutName, entry.entry.expiresMs, renewedAt) : null;
  if (observed === null) return;
  lifetimeShortfallReported = true;
  process.stderr.write(`fgos: credential refresh-ahead: a renewed ${layoutName} access token lives ${Math.round(observed / MINUTE_MS)} min, shorter than the ${Math.round(layout.tokenLifetimeMs / MINUTE_MS)} min the seat check assumes\n`);
}

async function renewInScratch({ layout, layoutName, provider, credentialSource, home, accountDir, key, lock, probeTimeoutMs, spawnFn, env, loadSqlite, now }) {
  const scratch = path.join(accountDir, `${SCRATCH_PREFIX}${process.pid}-${now()}`);
  const files = credentialSource.kind === 'codex-home' ? layout.files : credentialSource.files;
  try {
    fs.mkdirSync(scratch, { recursive: true, mode: 0o700 });
    copyCredentialFiles(scratch, home, files, { loadSqlite });
    layout.markDue(scratch, [key], { loadSqlite });
  } catch {
    try { fs.rmSync(scratch, { recursive: true, force: true }); } catch { /* the next holder removes it */ }
    return { status: 'failed', reason: 'scratch-copy-failed' };
  }

  const plan = withKillTimeout(credentialProbeCommand({ ...credentialSource, home: scratch }), probeTimeoutMs, env);
  const renewedAt = now();
  const probe = plan
    // The call holds the account lock with this holder: if this process dies mid-call, nobody else
    // redeems the same single-use refresh token until the call has ended too.
    ? await runCredentialProbe(plan, { spawnFn: spawnFn ?? lock.spawnHolding, timeoutMs: probeTimeoutMs, env })
    : { ok: false, detail: 'no probe exists for this credential layout' };

  // Applied even when the call was judged a failure: a call killed at its time limit may already have
  // redeemed the refresh token, and the scratch copy then holds the only good pair.
  let applied;
  try {
    applied = applyRenewedCredential({ layoutName, sourceHome: home, copyHome: scratch, provider, requireFuture: true, now: now(), loadSqlite });
  } catch {
    // The scratch copy may be the only good pair: it stays for the next holder of the lock.
    return { status: 'failed', reason: 'apply-failed' };
  }
  if (applied.status === 'apply-deferred') {
    // The source could not say whether the copy is newer: it may hold the only good pair, so it moves to
    // the pending copies and the next holder of the account lock decides.
    try {
      const pendingDir = path.join(accountDir, PENDING_DIR);
      fs.mkdirSync(pendingDir, { recursive: true, mode: 0o700 });
      fs.renameSync(scratch, path.join(pendingDir, pendingName(now())));
      capPendingCopies(accountDir, layout, loadSqlite);
    } catch { /* the copy stays where it is, and is found there */ }
    recordFailure(accountDir, 'apply-deferred', now());
    return { status: 'failed', reason: 'apply-deferred' };
  }
  if (applied.status === 'unreadable' && applied.code === 'unreadable-json') {
    // The CLI's store write was cut off (pi truncates and rewrites its file in place): the half-written
    // file may hold part of a renewed login, so it is kept for hand recovery, outside the copies that are
    // applied or dropped automatically, and reported by `fgos doctor`.
    try {
      const tornDir = path.join(accountDir, TORN_DIR);
      fs.mkdirSync(tornDir, { recursive: true, mode: 0o700 });
      fs.renameSync(scratch, path.join(tornDir, pendingName(now())));
    } catch { /* the scratch copy stays where it is, and is found there */ }
    recordFailure(accountDir, 'torn-copy', now());
    return { status: 'failed', reason: 'torn-copy-kept' };
  }
  try { fs.rmSync(scratch, { recursive: true, force: true }); } catch { /* the next holder removes it */ }

  if (applied.status === 'applied') {
    clearFailure(accountDir);
    reportLifetimeShortfall({ layout, layoutName, provider, home, renewedAt, loadSqlite });
    return { status: 'renewed', reason: 'applied' };
  }
  const reason = !probe.ok ? 'probe-failed' : 'not-renewed';
  recordFailure(accountDir, reason, now());
  return { status: 'failed', reason };
}

/**
 * The renewal function a dispatch is opted in with. Passing it turns on refresh-ahead before a private
 * home is built and write-back when one is removed; without it neither runs.
 */
export function createCredentialRenewal(options = {}) {
  return function renewCredential({ provider, accountId, credentialSource, runtimeDir, liveSeatHomes, seatTimeoutMs }) {
    return refreshAhead({ ...options, ...(liveSeatHomes ? { liveSeatHomes } : {}), provider, accountId, credentialSource, runtimeDir, seatTimeoutMs });
  };
}

// ---------------------------------------------------------------------------------------------------
// Write-back at private-home removal
// ---------------------------------------------------------------------------------------------------

/**
 * Where a login renewed inside a private home is written back: the account's store and its pending copies.
 * Only the host records it (the attempt's finalization descriptor, outside every grant of the sandbox);
 * nothing inside the home ever names it.
 */
export function credentialWriteBackTarget({ provider, accountId, credentialSource, runtimeDir }) {
  const layoutName = credentialLayout(credentialSource);
  const home = expandCredentialHome(credentialSource?.home);
  if (!layoutName || !home || typeof runtimeDir !== 'string' || !path.isAbsolute(runtimeDir)) return null;
  const store = credentialSource.cli ?? null;
  if (!credentialStoreDir(runtimeDir, provider, accountId, store)) return null;
  return { provider, accountId, kind: credentialSource.kind, home, layout: layoutName, runtimeDir, ...(store ? { store } : {}) };
}

function validWriteBack(value) {
  return isObject(value)
    && typeof value.home === 'string' && path.isAbsolute(value.home)
    && typeof value.runtimeDir === 'string' && path.isAbsolute(value.runtimeDir)
    && Object.hasOwn(LAYOUTS, value.layout)
    && (value.store === undefined || typeof value.store === 'string');
}

// A login file that is a link, a pipe or a device is already no login (judgeCopy); any other read error on it, and
// any error but absence on a sidecar, would otherwise keep the home for a login that cannot be copied.
function homeFilesReadable(layout, homeDir) {
  for (const name of [...layout.files, ...(layout.sidecars ?? [])]) {
    try { readCopyBytes(path.join(homeDir, name)); } catch (err) {
      if (err?.code === 'ENOENT' || (layout.files.includes(name) && UNSAFE_COPY_ERRORS.has(err?.code))) continue;
      return false;
    }
  }
  return true;
}

/**
 * Called just before a private home is deleted. `writeBack` is the target the host recorded for the home
 * (`credentialWriteBackTarget`), never anything read from inside the home; the home's own files are read
 * only through the agent-file door. When the home holds a login newer than the source's, stage a copy of
 * agent origin beside the source; it is never applied here (the next refresh-ahead applies it after the probe).
 * When the account lock is free (tried once, never waited for), redundant pending copies are dropped
 * (capPendingCopies). Never throws. Returns `{status: 'none'|'unchanged'|'staged'|'failed', code?,
 * keepHome?}` (`keepHome`: no copy is safe in the pending copies yet and the home may hold the only good pair, so
 * it must not be removed); `code` is a fixed word.
 */
export function writeBackRenewedCredential(homeDir, writeBack, { loadSqlite = defaultLoadSqlite, now = Date.now, tryLock = tryAcquireAccountLock } = {}) {
  if (writeBack === undefined || writeBack === null) return { status: 'none' };
  if (!validWriteBack(writeBack)) return { status: 'failed', code: 'invalid-target' };
  const layout = LAYOUTS[writeBack.layout];
  const accountDir = credentialStoreDir(writeBack.runtimeDir, writeBack.provider, writeBack.accountId, writeBack.store ?? null);
  if (!accountDir) return { status: 'failed', code: 'invalid-target' };
  // Until a copy is safe in pending/, the private home may hold the only good pair: a failure before that
  // says `keepHome`, and the caller must not remove it.
  let safe = false;
  // A home is written back once its attempt's processes are gone: a login file it left that cannot be read (no
  // permission, a directory, a device) is no login, and must not keep the home forever (`home-unreadable`).
  if (!homeFilesReadable(layout, homeDir)) return { status: 'failed', code: 'home-unreadable' };
  try {
    if (copyIsNewer({ layout, provider: writeBack.provider, sourceHome: writeBack.home, copyHome: homeDir, now: now(), loadSqlite }) === 'not-newer') return { status: 'unchanged' };

    const pendingDir = path.join(accountDir, PENDING_DIR);
    const staging = path.join(pendingDir, `.tmp-${process.pid}-${crypto.randomBytes(4).toString('hex')}`);
    fs.mkdirSync(staging, { recursive: true, mode: 0o700 });
    const final = path.join(pendingDir, pendingName(now(), AGENT_ORIGIN));
    try {
      layout.stage(homeDir, staging, { loadSqlite });
      // On disk before the rename, and the rename on disk before the home may go.
      syncTree(staging);
      fs.renameSync(staging, final);
      syncPath(pendingDir);
    } catch (err) {
      try { fs.rmSync(staging, { recursive: true, force: true }); } catch { /* nothing left to do */ }
      return { status: 'failed', code: err?.message === 'sqlite-unavailable' ? 'sqlite-unavailable' : 'stage-failed', keepHome: true };
    }
    safe = true;
    const lock = tryLock({ runtimeDir: writeBack.runtimeDir, provider: writeBack.provider, accountId: writeBack.accountId });
    if (lock) {
      try { capPendingCopies(accountDir, layout, loadSqlite); } finally { try { lock.release(); } catch { /* the staged copy is already safe */ } }
    }
    return { status: 'staged' };
  } catch {
    return safe ? { status: 'staged' } : { status: 'failed', code: 'write-back-failed', keepHome: true };
  }
}
