import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { detectNewPending, formatStatusLine, pendingQuestions } from '../../scripts/herdr-cockpit-notify.mjs';

function q(id, title = `Title ${id}`) {
  return { id, title };
}

// --- pendingQuestions: one list from the question door's answer ------------

test('pendingQuestions lists store questions by id, then Workflow gates and parked asks by ref', () => {
  const data = {
    needsYou: 3,
    questions: [{ id: 'q-aaaaaaaaaa', headline: 'Pick a lane', state: 'open' }],
    work: {
      gates: [{ ref: 'workflow:wf-run-1#close', question: 'Bring in that expertise?', answerDoor: 'fgos workflow answer' }],
      asks: [{ ref: 'work:tsk-1', title: 'Old item', question: 'Which file?', answerDoor: 'fgos answer' }],
    },
  };
  assert.deepEqual(pendingQuestions(data), [
    { id: 'q-aaaaaaaaaa', title: 'Pick a lane' },
    { id: 'workflow:wf-run-1#close', title: 'Bring in that expertise?' },
    { id: 'work:tsk-1', title: 'Old item' },
  ]);
});

test('pendingQuestions reads an answer without a work part, or no data, as nothing pending', () => {
  assert.deepEqual(pendingQuestions({ questions: [] }), []);
  assert.deepEqual(pendingQuestions(undefined), []);
});

// --- detectNewPending: dedup, re-entry, multi-question ----------------------

test('a question newly pending with an empty previously-seen set is returned in newlyPending', () => {
  const { newlyPending, currentPendingIds } = detectNewPending(new Set(), [q('a')]);
  assert.deepEqual(newlyPending, ['a']);
  assert.deepEqual([...currentPendingIds], ['a']);
});

test('a question already seen and still pending is not re-fired, but stays in currentPendingIds', () => {
  const { newlyPending, currentPendingIds } = detectNewPending(new Set(['a']), [q('a')]);
  assert.deepEqual(newlyPending, []);
  assert.deepEqual([...currentPendingIds], ['a']);
});

test('a question that stops pending and later pends again notifies again (seen-set is "currently pending")', () => {
  const cycle1 = detectNewPending(new Set(), [q('a')]);
  assert.deepEqual(cycle1.newlyPending, ['a']);
  const cycle2 = detectNewPending(cycle1.currentPendingIds, []);
  assert.deepEqual(cycle2.newlyPending, []);
  assert.deepEqual([...cycle2.currentPendingIds], []);
  const cycle3 = detectNewPending(cycle2.currentPendingIds, [q('a')]);
  assert.deepEqual(cycle3.newlyPending, ['a']);
});

test('multiple simultaneous new questions are all returned', () => {
  const { newlyPending } = detectNewPending(new Set(), [q('a'), q('b')]);
  assert.deepEqual(newlyPending.sort(), ['a', 'b']);
});

test('detectNewPending accepts a plain array for previouslySeenIds, not only a Set', () => {
  const { newlyPending } = detectNewPending(['a'], [q('a')]);
  assert.deepEqual(newlyPending, []);
});

// --- formatStatusLine: how many wait on a person ----------------------------

test('formatStatusLine counts the pending questions behind a timestamp prefix', () => {
  assert.match(formatStatusLine([q('a'), q('b')]), /^\[.+\] needs you: 2$/);
});

test('formatStatusLine with nothing pending says so and still carries the timestamp prefix', () => {
  assert.match(formatStatusLine([]), /^\[.+\] \(nothing waits on you\)$/);
});
