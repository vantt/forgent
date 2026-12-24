# Workflow edit trial (criterion 14)

Run 2026-12-24 in a throwaway local clone of the branch, at the tip that carries the fixes of this session
(`d98e560376`). The scratch commit exists only in that clone, never in the branch.

Edit: `coding/plan` gets a new purpose text, a reordered activity list and one read-only operation `check-wording`
under the writing role `implementer`, with the existing proof kind `review-verdict` and its task-spec; one route row
(`discussion:settled`) gets a new reason and `mayInstead`. `fgos workflow compile` passed (no loosening reported).
No `.rs` file changed.

## Result

| command | result |
|---|---|
| `fgos coding test run --base HEAD~1` (whole Rust workspace selected, 177 Node files) | exit 0; Rust 6829 passed, 0 failed; Node 1501 tests, 1498 pass, 0 fail, 3 skipped |
| `node scripts/run-tests.mjs test/cli/fgos-workflow-propose.test.mjs test/setup/packaged-definitions.test.mjs` | 6 pass, 0 fail |

`fgos-supervision` and `fgos-coding` are part of the workspace run.

## Diff (without the generated `compiled.json`)

```diff
diff --git a/domains/coding/registry.yaml b/domains/coding/registry.yaml
index d46f0f660e..e1305f9bd8 100644
--- a/domains/coding/registry.yaml
+++ b/domains/coding/registry.yaml
@@ -113,7 +113,7 @@ workflowFor:
   "*":
     "item:init": { should: coding/discover, reason: one machine pass judges whether the request is clear }
     "discussion:open": { should: coding/shape, reason: the owner settles what the machine pass could not }
-    "discussion:settled": { should: coding/plan, reason: locked decisions are planned before anything is built }
+    "discussion:settled": { should: coding/plan, reason: nothing is built from a decision nobody has planned, mayInstead: [none] }
     "plan:ready": { should: coding/deliver, reason: a ready plan runs under its lead once admitted }
     "plan:done": { should: coding/retro, reason: a lesson nobody writes down is met again, mayInstead: [coding/cleanup, none] }
     "learning:recorded": { should: coding/cleanup, reason: the keeper removes delivered worktrees and branches without waiting for the lesson and this records what stays, mayInstead: [none] }
diff --git a/domains/coding/task-specs/check-wording.md b/domains/coding/task-specs/check-wording.md
new file mode 100644
index 0000000000..d93c4cbe3a
--- /dev/null
+++ b/domains/coding/task-specs/check-wording.md
@@ -0,0 +1,21 @@
+# task-spec: check-wording
+
+domain: coding | role: implementer | requires-skill: fgos-coding-planning
+
+## Input
+- A draft plan under `plans/<dir>/`.
+
+## Output
+- A finding table of the sentences a stranger could read two ways; an empty table when there are none.
+
+## Gates
+- None.
+
+## Verify-template
+- N/A. A read, not a code artifact.
+
+## Collaboration
+
+| Trigger | Call | To | Reason | Bóng về mang |
+|---|---|---|---|---|
+| No trigger matches | — report — | | | |
diff --git a/domains/coding/workflows/plan.yaml b/domains/coding/workflows/plan.yaml
index 9264326ce1..116c130f21 100644
--- a/domains/coding/workflows/plan.yaml
+++ b/domains/coding/workflows/plan.yaml
@@ -27,6 +27,10 @@ steps:
         skills: [fgos-coding-validating]
         policy:
           rigor: standard
+      - id: check-wording
+        taskSpec: check-wording
+        role: implementer
+        skills: [fgos-coding-planning]
       - id: scout-blast-radius
         taskSpec: scout-blast-radius
         role: researcher
@@ -39,15 +43,16 @@ steps:
         skills: [fgos-researching]
 
 kind: guide
-purpose: Turn locked decisions into the smallest validated plan a lead can run unattended.
+purpose: Turn a settled discussion into the smallest plan a lead can run alone, with its wording read once.
 milestones:
   - { id: decisions-locked, subject: the settled discussion, evidence: the discussion settled, acceptedBy: reviewer or owner }
   - { id: plan-validated, subject: plan.md, evidence: "the plan's Reality check section plus the owner's Approve at stage approve-end-state", acceptedBy: reviewer and owner }
 activities:
   - { id: shape-plan, operation: planning/shape-plan, entry: [decisions-locked], produces: [plan-validated], effects: none, proof: none, unit: { pattern: solo } }
   - { id: validate-plan, operation: planning/validate-plan, entry: [decisions-locked], produces: [plan-validated], effects: none, proof: gate-verdict, unit: { pattern: reviewed } }
-  - { id: scout-blast-radius, operation: planning/scout-blast-radius, entry: [decisions-locked], produces: [], effects: none, proof: none }
   - { id: resolve-question, operation: planning/resolve-question, entry: [decisions-locked], produces: [], effects: none, proof: none }
+  - { id: check-wording, operation: planning/check-wording, entry: [decisions-locked], produces: [], effects: none, proof: review-verdict }
+  - { id: scout-blast-radius, operation: planning/scout-blast-radius, entry: [decisions-locked], produces: [], effects: none, proof: none }
 decisions:
   - at: decisions-locked
     should: [shape-plan, validate-plan]
```
