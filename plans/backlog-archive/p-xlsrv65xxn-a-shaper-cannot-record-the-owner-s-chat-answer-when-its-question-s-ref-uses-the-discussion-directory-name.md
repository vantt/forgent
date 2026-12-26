---
id: p-xlsrv65xxn
title: A shaper cannot record the owner's chat answer when its question's ref uses the discussion directory name
status: done
statusC: done
area: questions
workType: task
created: 2026-12-24
createdBy: shaper:fgos-jlzj@fg-server2
---

# Why

On 2026-12-24 the owner answered A in a shaper's chat. `fgos questions answer q-2ima5h7cf2 --option A` was refused answer-not-owner. The ref was discussion:ds-2wtoh47ykq-discover-p-efs4d6tw4k#Q1, the directory-name form that the ask door accepts and fgos-shaping's exits.md allows. is_own_discussion (packages/questions/rust/src/refcheck.rs:130) compares the ref's name with topic_of_dir(<branch dir>), which strips the ds- id, so the full name never matches. Asking again as discussion:discover-p-efs4d6tw4k#Q1 and answering worked at once. Several open shaper questions on that day use the full form.

# Done when

A shaper records the owner's answer to a question of its own discussion whether the ref names the topic or the directory; another discussion's question is still refused answer-not-owner; a test owns both forms.

# Notes

Found by reading the source and by the re-ask; no test was run. Also seen: the refusal text blames an agent CLI among the ancestors, which hides the real cause, and `fgos questions answer --help` does not mention --on-word-of.
