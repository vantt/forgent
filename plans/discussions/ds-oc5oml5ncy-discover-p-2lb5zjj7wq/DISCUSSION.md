---
id: ds-oc5oml5ncy
title: "Discovery: Other projects use component authority: how a project builds its first model, the default layerings for a new project, and the reader for the next language after Node and Rust (component-authority, priority P1; source: owner via Miu, 2026-11-28)"
status: open
source:
  - p-2lb5zjj7wq
created: 2026-12-25
case: wf-run-1798163177210-1185b19a
---

# Discovery: Other projects use component authority: how a project builds its first model, the default layerings for a new project, and the reader for the next language after Node and Rust (component-authority, priority P1; source: owner via Miu, 2026-11-28)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The dependency on p-glsrogszi7 is met and a first-model path partly exists, but the third edge reader cannot be planned because no language and no real project needing it are recorded.

**Open: the missing point**

> Which language gets the next edge reader, and which real project needs it. This is what shape has to settle. A related scope point for the same discussion: whether the first-model and default-layerings parts should go ahead on their own while the reader waits for such a project. The command-or-template choice and the default values are design work that planning can do; they are not why the verdict is unclear.

**Evidence**

> plans/backlog/p-2lb5zjj7wq-other-projects-use-component-authority-first-model-default-layerings-next-language-reader.md:20 - the reader's language is to be chosen with a real project that needs it
> plans/backlog/p-2lb5zjj7wq-other-projects-use-component-authority-first-model-default-layerings-next-language-reader.md:25 - the row says the language choice needs a shaper discussion
> docs/platform/component-authority/spec.md:188 - Node and Rust are the step A readers; another language is added when a project needs it
> plans/discussions/ds-zfqskcns7j-component-authority-scope-and-levels/DISCUSSION.md:131 - settled decision CAS-D17 says the same and names no next language
> domains/coding/rust/src/authority/check/edges.rs:36 - EdgeReader is the port a new reader implements
> domains/coding/rust/src/authority/check/edges.rs:49 - ts, py, go, java and other extensions are reported unchecked because no reader reads them
> domains/coding/rust/src/authority/check/edges.rs:55 - the registered readers are Node, Rust, Cargo and domain-scope
> plans/backlog.md:1135 - p-glsrogszi7 (hard-coded MODEL_DIR) is done
> core/config-standard/authority.yaml:6 - authority.modelDir defaults to .fgos/authority/model
> domains/coding/rust/src/authority/declare.rs:38 - the model a new project starts from has no layerings, no domains and empty coverage roots
> domains/coding/rust/src/authority/declare.rs:233 - the first declare bootstraps that empty model when the directory is absent
> packages/component-authority/model/layers.yaml:52 - this repository's stack values describe fgOS components, so they cannot be copied as another project's defaults
> packages/component-authority/model/layers.yaml:128 - domain names and coverage roots are per-project data in layers.yaml

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Other projects use component authority: how a project builds its first model, the default layerings for a new project, and the reader for the next language after Node and Rust (component-authority, priority P1; source: owner via Miu, 2026-11-28)
> 
> 
> # Why
> 
> Component authority works only on this repository today. A project that adopts fgOS has no way to start its model, no default layerings, and no reader for code in a language other than Node or Rust. Step B of the layering work leaves the next language open until a real project needs it.
> 
> # Done when
> 
> - A documented way for a project to create its first model, with a command or a checked starting template.
> - Default layerings for a new project (the four named layerings with sensible values), overridable.
> - A reader for the next language after Node and Rust, chosen with a real project that needs it, behind the same port as the existing readers.
> - One test builds a model for a scratch project and shows the checks run on it.
> 
> # Notes
> 
> Depends on `p-glsrogszi7` (MODEL_DIR hard-coded). Needs a shaper discussion for the language choice.

**Open point**

> Which language gets the next edge reader, and which real project needs it. This is what shape has to settle. A related scope point for the same discussion: whether the first-model and default-layerings parts should go ahead on their own while the reader waits for such a project. The command-or-template choice and the default values are design work that planning can do; they are not why the verdict is unclear.

Source: p-2lb5zjj7wq
