---
id: process-outside-code
kind: procedure
owner: core
scope: repo
mode: append
specificity: 10
title: Process stays out of code
description: Before writing a process step into code, ask who will want to change it; organisation process lives in workflows, skills and configuration, code gives tools and facts
lifecycle: live
valid_from: 2026-12-28
---

# Process stays out of code

Before writing a process step (who does what, when, in what order) into code, ask who will want to change it, and how:

- changing it changes the product (a payment flow): code;
- the organisation tunes its values, order or moment (which checks a verify runs, and when): a deterministic tool in
  code that reads the choice from configuration;
- what comes next depends on the situation (marketing work, coordination, closing a piece of work): workflows, skills,
  task-specs and personas, and the agent decides; code gives the tool and the facts in time.

Code always guards what must never be wrong: permission, an irreversible act, data safety, the correctness of the
operation itself. When planning or reviewing a change, answer this question for every step it puts into code.
