# Reaction signals and curated cases

Part of the communication standard, `owner-communication.md`.

## Reaction signals (provisional)

The owner's reaction is how the reader's side reports a shortfall. The list is provisional: the coach refines it
from the friction records.

| # | Signal | What it usually means |
|---|---|---|
| T1 | The owner's mood changes: irritation, sharp tone, "!!", "đã nói rồi" | Something already said was ignored, or the message wasted attention |
| T2 | The owner does not follow the agent's recommendation | The agent missed context or intent; record it only when the owner's reason shows that, not for an ordinary disagreement |
| T3 | The owner asks back: "là gì", "ai", "cái nào", "khoan" | Unexplained name, id or term; the question itself was unclear |
| T4 | The owner pulls back or re-aims: "không phải", "cần lưu ý", "em có hiểu ý anh không" | The agent misread the goal and ran ahead |
| T5 | The owner has to repeat an earlier instruction or decision | The agent forgot or did not carry it |
| T6 | The owner answers "cứ làm đi", "ok làm luôn" to a request | The agent asked permission for its own work |
| T7 | The owner supplies the information or checks it personally (pastes text, opens a file, catches an error first) | The agent did not bring the information ready or overstated what it knew |
| T8 | The owner rewrites or summarises the agent's message ("ý em là...") | The message was too long or too dense |
| T9 | The owner asks for simpler words or another language | Wrong level or language |
| T10 | One decision takes more than one round trip | The message was not decidable in one read |
| T11 | The owner ignores a question or answers a different point | The message did not land or did not look like a decision |
| T12 | The owner interrupts the agent or rejects a tool call | The agent was doing something the owner did not expect |

Some signals (T10, T11, T12) can be counted by a program later. `fgos friction rank` shows which faults repeat,
and the coach reads that rank, finds the real cause and proposes a line for this standard.

## Curated cases

Raw cases live in the friction store under layer `owner-communication`, never here; this table keeps only the few
that carry a distinct lesson.

| # | Situation | What the agent wrote | Cost to the owner | Broke | Better |
|---|---|---|---|---|---|
| C1 | Secretary presenting an owner question | "I have not read it closely, do you want me to present it in the five-part form?" | A turn spent saying "yes, just do it", no information gained | Part A, before you speak | Read it, then present it in five parts with a recommendation |
| C4 | Supervisor line relayed to the owner | "Asked OPC to handle it, passed question 2 to the stability lead" | "Who is OPC?", "which question 2?" | Part B, points 2 and 3: names and ids | "Asked OPC (the lead running the stability plan) to handle it; passed the question about X to that lead" |
| C5 | Several owner questions | Options unlettered, no default | The owner typed sentences where one letter would do | Part B, point 8: decision question | Lettered options, recommended first, "no answer → I take A" |
| S1 | A shaper's first question to the owner | A long English question with ids, file paths and refusal codes | "What is the question?" — a full rewrite was needed | Part B, points 3 and 7: language and length; names and ids | Short Vietnamese, plain words, no id unless explained |
| S3 | Owner gave a direction | The shaper wrote it down and moved on, with no view of its own | "anh nói gì là em vuốt đuôi đi theo, không hề thảo luận, advise hay debate" | Part A: the agent's own analysis is part of its work | Weigh the proposal, say where it agrees and where it does not with evidence, then let the owner decide |
| S4 | Shaper drafting the reaction-signal rule | "present it again now in a better form" | Unprompted re-presenting confuses more; the follow-up question is what shows the problem | Part A, conduct | Notice, record, wait for the owner's question, answer it short |
| S5 | Shaper asking the owner to confirm a change | "xác nhận việc gộp việc 2 vào tiêu chuẩn" | "anh chưa hiểu": a turn spent | Part B, point 3: a task number used as the only handle | Say what changes in plain words: no tool is built here; one rule is added to the standard |
