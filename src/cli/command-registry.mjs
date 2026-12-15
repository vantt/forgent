// command-registry.mjs — the verb surface as the legacy payload reads it, loaded from the two files the
// host-runtime component owns and edits by hand: the verb manifest (`command-manifest.json`, what
// `fgos --help --json` prints) and the route table (`command-routes.json`, what the host routes and
// what the shell does about the store). No verb list lives here.
//
// An entry is the manifest command with the route's store declarations under their registry names:
// `store` ('none' | 'open' | 'read' | 'require'), `native` (true when the host serves the whole verb, or
// the first positionals it serves), `mutatesStore`, `landsWork` and `eventStoreChild` (true, or a list
// of invocation shapes `'<sub>'`, `'<sub> --<flag>'`, `'<sub> --<flag>=true'`) and `retiredFlags`.
// apps/fgos/src/routing.rs proves the two files agree.

import fs from 'node:fs';

const readContract = (name) => JSON.parse(fs.readFileSync(new URL(`../../packages/host-runtime/contracts/${name}`, import.meta.url), 'utf8'));

const MANIFEST = readContract('command-manifest.json');
const ROUTES = readContract('command-routes.json');

export const MANIFEST_SCHEMA_VERSION = MANIFEST.schema_version;

function entryOf(command) {
  const route = ROUTES[command.name];
  if (!route) throw new Error(`command-routes.json has no route for verb "${command.name}"`);
  const native = route.route_kind === 'native' ? true : route.native_subcommands;
  return {
    ...command,
    store: route.store,
    ...(native !== undefined ? { native } : {}),
    ...(route.mutates_store !== undefined ? { mutatesStore: route.mutates_store } : {}),
    ...(route.lands_work !== undefined ? { landsWork: route.lands_work } : {}),
    ...(route.event_store_child !== undefined ? { eventStoreChild: route.event_store_child } : {}),
    ...(route.retired_flags !== undefined ? { retiredFlags: route.retired_flags } : {}),
  };
}

export const COMMAND_REGISTRY = MANIFEST.commands.map(entryOf);

const SHAPE = /^([a-z][a-z0-9-]*)(?: --([a-z][a-z0-9-]*)(=true)?)?$/;

/** One invocation shape of a store declaration, split: `{sub, flag?, exactlyTrue}`; null when it is not a shape. */
export function parseShape(shape) {
  const match = typeof shape === 'string' ? SHAPE.exec(shape) : null;
  return match ? { sub: match[1], ...(match[2] ? { flag: match[2], exactlyTrue: match[3] !== undefined } : {}) } : null;
}

/** A store declaration (`true`, or a list of shapes) resolved for one parseArgs result; absent is false. */
export function declared(field, positional = [], flags = {}) {
  if (field === true) return true;
  if (!Array.isArray(field)) return false;
  return field.some((shape) => {
    const parsed = parseShape(shape);
    if (!parsed || positional[0] !== parsed.sub) return false;
    if (!parsed.flag) return true;
    return parsed.exactlyTrue ? flags[parsed.flag] === true : flags[parsed.flag] !== undefined;
  });
}

/** Whether this invocation is served only by the native host (the whole verb, or its first positional). */
export function isNativeInvocation(entry, positional = []) {
  return entry?.native === true || (Array.isArray(entry?.native) && entry.native.includes(positional[0]));
}
