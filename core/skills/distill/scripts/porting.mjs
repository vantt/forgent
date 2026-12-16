// porting.mjs — the porting lifecycle of a learning area: its transition table and its record. Zero npm deps.
//
// The truth is one append-only JSONL file beside the human-readable log, `docs/distillery/porting-events.jsonl`:
// one `{ ts, type, payload }` line per event (`porting.add`, `porting.move`). `porting-log.md`'s Status column is
// rendered from the fold of that file (`distill.mjs move` resyncs it); every other column stays hand-edited.
//
// Statuses: candidate -> planned -> in-progress -> ported | adapted | rejected, plus candidate -> rejected.
// `ported`, `adapted` and `rejected` are terminal: no edge leaves them. A move names the status it expects
// (compare-and-set) or takes the record's current one; the read, the decision and the append happen under one lock
// file, so two processes racing the same id cannot both append.

import fs from "node:fs";
import path from "node:path";

/** Where a learning area keeps its porting events, relative to the project root. */
export const EVENTS_FILE = "docs/distillery/porting-events.jsonl";

/** The full flat status domain for a porting record. */
export const STATUSES = ["candidate", "planned", "in-progress", "ported", "adapted", "rejected"];

/** Error raised by this module; `category` is `validation`, `precondition` or `conflict`. */
export class PortingError extends Error {
  constructor(category, message) {
    super(message);
    this.name = "PortingError";
    this.category = category;
  }
}

const TRANSITIONS = Object.freeze([
  ["candidate", "planned"],
  ["candidate", "rejected"],
  ["planned", "in-progress"],
  ["in-progress", "ported"],
  ["in-progress", "adapted"],
  ["in-progress", "rejected"],
]);

/**
 * Decide whether `porting` can move to status `to` and return the event to append; never writes. A stale
 * `expectedStatus` is a `conflict` (checked first); an edge the table lacks is a `precondition`.
 */
export function transitionPorting({ porting, to, expectedStatus } = {}) {
  if (!porting || typeof porting !== "object" || Array.isArray(porting))
    throw new PortingError("precondition", 'transitionPorting: "porting" must be a porting record object.');
  if (typeof porting.id !== "string" || !porting.id)
    throw new PortingError("precondition", 'transitionPorting: "porting.id" must be a non-empty string.');
  if (typeof to !== "string" || !to)
    throw new PortingError("precondition", 'transitionPorting: "to" is required and must be a non-empty string.');
  if (expectedStatus !== undefined && porting.status !== expectedStatus)
    throw new PortingError(
      "conflict",
      `transitionPorting: expected status "${expectedStatus}" for porting "${porting.id}" but found "${porting.status}" — refusing to overwrite blindly.`,
    );
  const from = porting.status;
  if (!TRANSITIONS.some(([a, b]) => a === from && b === to))
    throw new PortingError("precondition", `transitionPorting: no transition from "${from}" to "${to}" for porting "${porting.id}".`);
  return { type: "porting.move", payload: { id: porting.id, from, to } };
}

/**
 * Fold events in order into `{ porting: { <id>: record } }`. The first add of an id stands (a second add reaches
 * the file only from a merge of two clones; it never replaces the record or resets a moved status); an event type
 * this fold does not know is skipped.
 */
export function foldPortingEvents(events) {
  const view = { porting: {} };
  for (const event of events) {
    if (event.type === "porting.add") {
      const item = event.payload;
      if (item && typeof item === "object" && typeof item.id === "string" && !view.porting[item.id]) view.porting[item.id] = { ...item };
    } else if (event.type === "porting.move") {
      const item = view.porting[event.payload?.id];
      if (item) item.status = event.payload.to;
    }
  }
  return view;
}

const eventsPath = (root) => path.join(root, EVENTS_FILE);

/** Every event of the area, in order; no file is no events. A line that is not an event fails closed. */
export function readPortingEvents(root) {
  let text;
  try {
    text = fs.readFileSync(eventsPath(root), "utf8");
  } catch (e) {
    if (e.code === "ENOENT") return [];
    throw e;
  }
  return text.split("\n").filter((line) => line.trim()).map((line, i) => {
    let event;
    try { event = JSON.parse(line); } catch { event = null; }
    if (!event || typeof event.type !== "string")
      throw new PortingError("validation", `${EVENTS_FILE} line ${i + 1} is not a porting event; fix or remove that line.`);
    return event;
  });
}

/** The current view, folded from the events file. */
export const listPorting = (root) => foldPortingEvents(readPortingEvents(root));

const LOCK_WAIT_MS = 5000;

// One writer at a time: an exclusive lock file beside the events file. A lock left by a killed writer is named in
// the refusal, so the person removes it once nothing writes.
function withLock(root, fn) {
  const lock = `${eventsPath(root)}.lock`;
  fs.mkdirSync(path.dirname(lock), { recursive: true });
  const until = Date.now() + LOCK_WAIT_MS;
  for (;;) {
    try {
      fs.closeSync(fs.openSync(lock, "wx"));
      break;
    } catch (e) {
      if (e.code !== "EEXIST") throw e;
      if (Date.now() > until)
        throw new PortingError("conflict", `another writer holds ${path.relative(root, lock)}; retry, or remove it if no distill process runs`);
      Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 20);
    }
  }
  try {
    return fn();
  } finally {
    fs.rmSync(lock, { force: true });
  }
}

function append(root, event) {
  const line = `${JSON.stringify({ ts: new Date().toISOString(), ...event })}\n`;
  const fd = fs.openSync(eventsPath(root), "a");
  try {
    fs.writeSync(fd, line);
    fs.fsyncSync(fd);
  } finally {
    fs.closeSync(fd);
  }
  return event;
}

/** Seed a candidate record; a known id is refused. */
export function addPorting(root, entry) {
  if (!entry || typeof entry.id !== "string" || !entry.id.trim())
    throw new PortingError("validation", 'addPorting: entry requires a non-empty "id".');
  return withLock(root, () => {
    if (listPorting(root).porting[entry.id]) throw new PortingError("validation", `porting "${entry.id}" already exists.`);
    return append(root, { type: "porting.add", payload: { ...entry, status: "candidate" } });
  });
}

/** Move a record to `to`; the lookup, the compare-and-set and the append share one held lock. */
export function movePorting(root, { id, to, expectedStatus } = {}) {
  return withLock(root, () => {
    const porting = listPorting(root).porting[id];
    if (!porting) throw new PortingError("validation", `porting "${id}" not found.`);
    return append(root, transitionPorting({ porting, to, expectedStatus }));
  });
}

/**
 * Take over events recorded elsewhere (the platform's former `project:porting` stream, as `fgos events export`
 * writes them): each `{ type | eventType, payload, ts }` line of `exported` becomes one line here, in order. Refused
 * when the area already has events, so it runs once.
 */
export function importPortingEvents(root, exported) {
  return withLock(root, () => {
    if (readPortingEvents(root).length > 0)
      throw new PortingError("precondition", `${EVENTS_FILE} already holds events; the import runs only into an empty file`);
    const events = exported.split("\n").filter((line) => line.trim()).map((line) => JSON.parse(line))
      .map((record) => ({ ts: record.ts ?? null, type: record.type ?? record.eventType, payload: record.payload ?? {} }))
      .filter((event) => event.type === "porting.add" || event.type === "porting.move");
    fs.mkdirSync(path.dirname(eventsPath(root)), { recursive: true });
    fs.writeFileSync(eventsPath(root), events.map((event) => `${JSON.stringify(event)}\n`).join(""));
    return events.length;
  });
}
