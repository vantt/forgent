# Phase 5: Operation choice reads stored run results through a byte cap

Capability: `code:implement`. Row: `p-q5zrq4pisc`.

## Facts

`src/runner/operation-choice.mjs` (about :196 and :198) reads each run's `run.json` and `result.json` whole with
`fs.readFileSync` before `JSON.parse`; a worker writes those files. `readAgentFileSync(filePath, maxBytes)`
(`src/native/proof-helpers.mjs:73`) already reads an agent-written file with a cap and throws `E2BIG` past it.

## Steps

1. Both reads go through `readAgentFileSync` with one cap constant; an over-cap file is skipped exactly as an unreadable
   one is (the existing `catch { continue; }`), so the other runs of the assignment still count.
2. A case in `test/runner/operation-choice.test.mjs`: an over-cap `result.json` is skipped and the other runs are still
   chosen from.

## Verify

`node --test test/runner/operation-choice.test.mjs` passes. No new Node file.
