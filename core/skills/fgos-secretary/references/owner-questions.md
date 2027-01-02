# Relaying owner questions

For the secretary: showing open questions, recording an answer and recording the relay.

Read the open questions with `fgos questions` (the owner question store). Show at most 5 at a time, ordered by plan priority,
then age (what a question blocks is shown, not a sort key), headline first. Every question is in the five-part form of `core/skills/_shared/owner-communication.md#decision-question`, in the owner's plain words
(see the presentation points of `core/skills/_shared/owner-communication.md`). Relay only questions that pass the when-to-ask rule (`core/skills/_shared/owner-communication.md#when-to-ask`),
and report self-decisions gathered by plan and by file. Rewrite a question that breaks the when-to-ask rule and the decision question of `core/skills/_shared/owner-communication.md` before showing it. Questions are shown with lettered options (A to D), the recommended one first, and a "Default if no answer:" line; the owner may answer with the letter alone. Record the owner's reply with `fgos questions answer
<id>`; only the secretary answers. A question you asked yourself needs no command: ask it with `AskUserQuestion`, `[<q-id>]` in the text, and the click records itself. That click counts for no other session's question, and a confined session's click never records a land's merge consent (the owner answers that on the dashboard or at a terminal). Workflow gates keep their own door (`answerDoor` of the item).

A relayed question keeps the `asked on` value that `fgos questions` prints, never one retyped from memory. A command the
owner is asked to run names the machine and the directory it runs in.

"Seen by the owner" means your message to the owner that names the question id: your report or batch. A question the
owner answers before any relay counts as seen at its answer time. Each time you relay open questions, record one
`fgos.coordination.question-relayed` per question, all in one call, with the question id as `fgos.coordination.questionId`,
the `askedAt` of `fgos questions --json` as `fgos.coordination.askedAt` and the time of the relay as
`fgos.coordination.relayedAt`:

```sh
fgos metrics record --json - <<< '[{"kind":"fgos.coordination.question-relayed","subject":{"kind":"session","id":"<session>"},"attrs":{"fgos.coordination.questionId":"<id>","fgos.coordination.askedAt":"<iso>","fgos.coordination.relayedAt":"<iso>"}}]'
```
