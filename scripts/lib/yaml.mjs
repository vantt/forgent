// yaml.mjs -- the repo-tooling YAML door (D-R10): every YAML read of a script goes through parseYaml, and nothing
// here decides what YAML means. The parser is the Rust `fgos-yaml-doc` crate behind the combined addon's `yaml`
// namespace, `tool` profile, reached through `native-door.mjs`; a script that cannot load the addon fails every read
// with the door's own named error. When the release stops shipping the addon, this module is the one place a script
// parser is swapped in (door row `yaml-parser-loads`).
import { fromDoorJson, nativeDoor } from './native-door.mjs';

/** A refusal of the parser: the rule, the file and the 1-based position, never a value of the input. */
export class YamlParseError extends Error {
  constructor({ id, file, line, column }) {
    const where = Number.isInteger(line) && Number.isInteger(column) ? ` (line ${line}, column ${column})` : '';
    super(`${file}: ${id}${where}`);
    Object.assign(this, { name: 'YamlParseError', code: id, rule: id, file, line, column });
  }
}

/** One YAML document with the `tool` profile; empty or comment-only input is `null`. A refusal throws a YamlParseError naming `filename`. */
export function parseYaml(text, { filename } = {}) {
  const file = filename ?? 'YAML input';
  let parts;
  try {
    parts = nativeDoor().yaml.parse(text, file);
  } catch (err) {
    let refusal;
    try { refusal = JSON.parse(err.message); } catch { /* not a refusal of the parser */ }
    throw typeof refusal?.id === 'string' ? new YamlParseError({ file, ...refusal }) : err;
  }
  return fromDoorJson(parts.json, { special: parts.special });
}

const FRONTMATTER_BLOCK = /^---\r?\n([\s\S]*?)\r?\n---\r?\n/;

/** The leading `---` fenced block cut off unparsed: `{ block, source, body }`; no block gives empty `block` and `source`. */
export function cutFrontmatter(text) {
  const match = typeof text === 'string' ? FRONTMATTER_BLOCK.exec(text) : null;
  if (!match) return { block: '', source: '', body: text };
  return { block: match[0], source: match[1], body: text.slice(match[0].length) };
}

/** The leading fenced block parsed: `{ meta, body, block }`; no or empty block gives `{}`, a block that is not a mapping throws. */
export function readFrontmatter(text, file) {
  const { block, source, body } = cutFrontmatter(text);
  if (!block) return { meta: {}, body, block };
  const parsed = parseYaml(source, { filename: file });
  if (parsed === null) return { meta: {}, body, block };
  if (typeof parsed !== 'object' || Array.isArray(parsed)) {
    throw new YamlParseError({ id: 'frontmatter-not-a-mapping', file: file ?? 'YAML input', line: 2, column: 1 });
  }
  return { meta: parsed, body, block };
}
