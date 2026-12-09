// One wiring proof of the Node YAML door over the addon's `yaml` namespace. What YAML text means (the `tool`
// profile, every refusal rule, the alias and size bounds) is owned by the fgos-yaml-doc golden fixtures, one
// runner in packages/yaml-doc/rust/tests/golden_parse.rs over packages/yaml-doc/contracts/fixtures/parse.v1.json.
// The cases of the earlier Node test now live there as: plain-values, plain-scalar-root, integer-root,
// syntax-error-position, null-*, multi-doc-*, dup-key-*, core-*, merge-key-*, tag-*, alias-*, flat-*, proto-keys-*,
// indent-nested, blockscalar-blank-*, anchored-keys. The vendored-parser hash test left with the vendored file. A process without the addon fails with the door error (the loader refusal is owned by test/git/native-load.test.mjs; that the door has no other parser to fall back to is owned by the no-parser-import guard in test/architecture.test.mjs).
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { YamlParseError, describeYamlError, parseYaml, readFrontmatter, cutFrontmatter, writeFrontmatter } from '../../src/config/yaml.mjs';

test('a document reaches JavaScript as plain values, own __proto__ keys and restored non-finite floats', () => {
  assert.deepEqual(parseYaml('a: 1\nb: [x, .nan]\nc:\n  - d: true\n  - null\n'), { a: 1, b: ['x', NaN], c: [{ d: true }, null] });
  assert.equal(parseYaml('-.inf'), -Infinity);
  assert.equal(parseYaml('# nothing but a comment\n'), null);
  const doc = parseYaml('__proto__: {polluted: yes}\nok: .inf\n');
  assert.equal(Object.getPrototypeOf(doc), Object.prototype);
  assert.deepEqual(Object.keys(doc), ['__proto__', 'ok']);
  assert.equal(Object.getOwnPropertyDescriptor(doc, '__proto__').value.polluted, 'yes');
  assert.equal(doc.ok, Infinity);
  assert.equal({}.polluted, undefined);
});

test('a refusal names the rule, the file, the line and the column and never echoes the input', () => {
  assert.throws(
    () => parseYaml('a: [SECRET-7731,\nb: }', { filename: 'broken.yaml' }),
    (err) => {
      assert.ok(err instanceof YamlParseError);
      assert.deepEqual([err.code, err.file, err.line], ['syntax-error', 'broken.yaml', 2]);
      assert.match(err.message, /^broken\.yaml: syntax-error \(line 2, column \d+\)$/);
      assert.match(describeYamlError(err), /^syntax error \(line 2, column \d+\)$/);
      assert.doesNotMatch(err.message, /SECRET/);
      return true;
    },
  );
  assert.throws(() => parseYaml('a: 1\n---\nb: 2\n'), /^YamlParseError: YAML input: multiple-documents/);
});

test('adversarial input is a named refusal and the process keeps running', () => {
  assert.throws(() => parseYaml(`${'['.repeat(200_000)}`), (err) => err instanceof YamlParseError && /^(depth-exceeded|node-limit)$/.test(err.rule));
  const bomb = ['l0: &l0 [x, x, x, x, x, x, x, x, x]'];
  for (let i = 1; i < 9; i++) bomb.push(`l${i}: &l${i} [${Array(9).fill(`*l${i - 1}`).join(', ')}]`);
  assert.throws(() => parseYaml(`${bomb.join('\n')}\n`), (err) => err instanceof YamlParseError && /^(alias-limit|expanded-too-large|node-limit)$/.test(err.rule));
  assert.deepEqual(parseYaml('still: alive'), { still: 'alive' });
});

test('readFrontmatter returns an empty meta and the whole text when there is no frontmatter block', () => {
  const text = '# Just a heading\nNo frontmatter here.\n';
  assert.deepEqual(readFrontmatter(text, 'a.md'), { meta: {}, body: text, block: '' });
  const unclosed = '---\ntitle: x\n# no closing fence\n';
  assert.deepEqual(readFrontmatter(unclosed, 'a.md'), { meta: {}, body: unclosed, block: '' });
});

test('readFrontmatter parses a block into typed values and returns the fenced source and the body, CRLF included', () => {
  const block = '---\ntype: decision\ntags: [a, "b c"]\nstatus: accepted\ndate: 2026-11-14\nnested:\n  ok: true\n---\n';
  const read = readFrontmatter(`${block}\n# Body\n`, 'a.md');
  assert.deepEqual(read.meta, { type: 'decision', tags: ['a', 'b c'], status: 'accepted', date: '2026-11-14', nested: { ok: true } });
  assert.equal(read.block, block);
  assert.equal(read.body, '\n# Body\n');
  const crlf = readFrontmatter('---\r\ntitle: x\r\n---\r\nbody\r\n', 'a.md');
  assert.deepEqual(crlf.meta, { title: 'x' });
  assert.equal(crlf.block, '---\r\ntitle: x\r\n---\r\n');
  assert.equal(readFrontmatter('---\n\n---\nbody\n', 'a.md').meta.constructor, Object);
  assert.deepEqual(readFrontmatter('---\n\n---\nbody\n', 'a.md').meta, {});
});

test('readFrontmatter refuses a block that is not valid YAML or not a mapping, naming the file', () => {
  assert.throws(() => readFrontmatter('---\ntitle: a: b\n---\n', 'docs/bad.md'), (err) => err instanceof YamlParseError && err.file === 'docs/bad.md');
  assert.throws(() => readFrontmatter('---\n- a\n- b\n---\n', 'docs/list.md'), (err) => err instanceof YamlParseError && err.file === 'docs/list.md' && err.rule === 'frontmatter-not-a-mapping');
  assert.throws(() => readFrontmatter('---\njust text\n---\n', 'docs/scalar.md'), (err) => err instanceof YamlParseError && err.file === 'docs/scalar.md');
});

test('readFrontmatter reads an ADR-shaped block with a list of ids', () => {
  const { meta } = readFrontmatter('---\ntitle: T\ndate: 2026-11-14\nstatus: accepted\nsupersedes: [D-ADR0001, D-ADR0002]\n---\n', 'a.md');
  assert.deepEqual(meta.supersedes, ['D-ADR0001', 'D-ADR0002']);
});

test('cutFrontmatter cuts the fenced block without parsing it, so a block that is not YAML still yields its bytes', () => {
  const text = '---\ndescription: Use when: the user asks\n---\nbody\n';
  assert.deepEqual(cutFrontmatter(text), { block: '---\ndescription: Use when: the user asks\n---\n', source: 'description: Use when: the user asks', body: 'body\n' });
  assert.deepEqual(cutFrontmatter('no block\n'), { block: '', source: '', body: 'no block\n' });
  assert.throws(() => readFrontmatter(text, 'bad.md'), YamlParseError);
});

test('writeFrontmatter writes a block that readFrontmatter reads back, and refuses meta that would not survive, naming the rule and the file', () => {
  const meta = { title: 'a: b', tags: ['x', 'y'], n: 3 };
  const text = writeFrontmatter(meta, '# Body\n', 'doc.md');
  assert.deepEqual(Object.keys(readFrontmatter(text).meta), ['title', 'tags', 'n']);
  const read = readFrontmatter(text, 'doc.md');
  assert.deepEqual([read.meta, read.body], [meta, '# Body\n']);
  const cyclic = {}; cyclic.self = cyclic;
  for (const [bad, id] of [[[1], 'frontmatter-not-a-mapping'], [cyclic, 'frontmatter-not-json'], [{ when: new Date(0), secret: 'SECRET-5521' }, 'frontmatter-not-round-trip']]) {
    assert.throws(() => writeFrontmatter(bad, '', 'doc.md'), (err) => err instanceof YamlParseError && err.rule === id && err.file === 'doc.md' && !/SECRET|1970/.test(err.message));
  }
});
