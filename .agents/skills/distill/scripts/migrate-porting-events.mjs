#!/usr/bin/env node
// migrate-porting-events.mjs — one-time move of a learning area's porting record into the skill's own events file
// (docs/distillery/porting-events.jsonl, see porting.mjs). Run from the project root.
//
// 1. Events the platform recorded before (the `project:porting` stream) are taken over as they are, in order:
//    `fgos events export --stream project:porting --out <tmp>` writes them, and the skill imports that file.
//    This step runs only while the skill's events file is empty.
// 2. Every porting-log.md row the events still lack is seeded: it replays the real transition chain
//    (add -> move x N) to its current status, which also proves every status is reachable. Rows already recorded are
//    skipped, so a rerun changes nothing.
//
// Not a distill.mjs verb: a migration that has done its job does not stay in the verb list.

import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { addPorting, importPortingEvents, listPorting, movePorting, readPortingEvents } from "./porting.mjs";

const ROOT = process.cwd();
const LOG_FILE = path.join(ROOT, "docs/distillery/porting-log.md");

function exportedEvents() {
  const out = fs.mkdtempSync(path.join(os.tmpdir(), "distill-porting-export-"));
  try {
    execFileSync("fgos", ["events", "export", "--stream", "project:porting", "--out", out], { cwd: ROOT, stdio: ["ignore", "ignore", "inherit"] });
    const file = path.join(out, "events.jsonl");
    return fs.existsSync(file) ? fs.readFileSync(file, "utf8") : "";
  } catch {
    return "";
  } finally {
    fs.rmSync(out, { recursive: true, force: true });
  }
}

function parseRows(logFile) {
  const lines = fs.readFileSync(logFile, "utf8").split("\n").filter((l) => /^\|/.test(l));
  const header = lines.find((l) => /feature/i.test(l));
  if (!header) throw new Error(`porting-log.md at ${logFile} has no table header row`);
  const cols = header.split("|").map((c) => c.trim().toLowerCase());
  const col = (...wants) => cols.findIndex((c) => wants.some((w) => c.startsWith(w)));
  const iFeature = col("feature");
  const iStatus = col("status");
  if (iFeature < 0 || iStatus < 0) throw new Error("porting-log.md header is missing a Feature or Status column");
  return lines
    .filter((line) => line !== header && !/^\|\s*-/.test(line))
    .map((line) => line.split("|").map((x) => x.trim()))
    .map((c) => ({ id: c[iFeature], status: c[iStatus] }))
    .filter((row) => row.id && row.status);
}

// The real chain from 'candidate' to each status; 'rejected' takes the direct candidate->rejected edge.
const CHAINS = {
  candidate: [],
  planned: ["planned"],
  "in-progress": ["planned", "in-progress"],
  ported: ["planned", "in-progress", "ported"],
  adapted: ["planned", "in-progress", "adapted"],
  rejected: ["rejected"],
};

// The export runs only into an empty events file; seeding then adds every log row the events still lack, so a rerun
// changes nothing and a row written into the log by hand later can be seeded the same way.
const imported = readPortingEvents(ROOT).length === 0 ? exportedEvents() : "";
if (imported.trim()) console.log(`imported ${importPortingEvents(ROOT, imported)} porting events from the project:porting stream`);
const existing = listPorting(ROOT).porting;
const counts = {};
for (const row of parseRows(LOG_FILE)) {
  if (existing[row.id]) continue;
  const chain = CHAINS[row.status];
  if (!chain) throw new Error(`porting-log.md row "${row.id}" has unknown status "${row.status}"`);
  addPorting(ROOT, { id: row.id });
  for (const to of chain) movePorting(ROOT, { id: row.id, to });
  counts[row.status] = (counts[row.status] || 0) + 1;
}
console.log(`seeded from porting-log.md: ${Object.entries(counts).map(([s, n]) => `${s}=${n}`).join(" ") || "nothing"}`);
