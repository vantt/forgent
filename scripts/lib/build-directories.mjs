// Where fgOS's build directories lie, read from Convention's declaration. These scripts build the host, so they run
// before any host can be asked and read the contract file itself.
import fs from 'node:fs';

const RULES = new URL('../../packages/convention/contracts/convention.rules.v1.json', import.meta.url);

/** The declared path of the build directory of `kind`, `/`-separated and relative to its root. */
export function buildDirectoryPath(kind) {
  const found = JSON.parse(fs.readFileSync(RULES, 'utf8')).buildDirectories.find((entry) => entry.kind === kind);
  if (!found) throw new Error(`no build directory of kind ${kind} is declared in the convention rules`);
  return found.path;
}
