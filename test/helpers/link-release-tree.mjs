import fs from 'node:fs';
import path from 'node:path';

/**
 * A second tree of the release at `from`, with every file hard-linked instead of copied: a release is over 150 MB,
 * and a test that only needs a candidate to differ in one file must not write the rest again. The two trees share
 * their bytes, so a file is changed only through `replaceFile`, never written in place.
 */
export function linkReleaseTree(from, to) {
  fs.mkdirSync(to, { recursive: true });
  for (const entry of fs.readdirSync(from, { withFileTypes: true })) {
    const source = path.join(from, entry.name);
    const destination = path.join(to, entry.name);
    if (entry.isDirectory()) linkReleaseTree(source, destination);
    else fs.linkSync(source, destination);
  }
}

/** Gives `file` in a linked tree new content as a file of its own, with the mode it had. */
export function replaceFile(file, content) {
  const { mode } = fs.statSync(file);
  fs.rmSync(file);
  fs.writeFileSync(file, content, { mode });
}
