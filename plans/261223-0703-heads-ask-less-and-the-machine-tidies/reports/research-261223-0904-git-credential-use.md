# Who uses `~/.ssh` and `~/.config/gh` from inside a cage

Read on 2026-12-23 at `0ea3ddd1a8`. Criterion 6 (`debt-ok`).

## Result

Confined seats are told to run `gh`, so `~/.config/gh` counts as used (no actual run was measured). The `ak-*` files
cited below are installed on the machine and ignored by git; the `gh` ruling rests on the tracked rule file
(`.fgos/instructions/outside/agentkit/development-rules.md`). Nothing is hidden and no code changes: not
`~/.config/gh`, not `{xdgConfigHome}/gh`, not `~/.ssh` (phase step 3 keeps all of them when either is used).

The list `MACHINE_PRIVATE_ROOTS` is compiled into the engine, so whatever it holds also reaches the confined heads and
workers of every other project fgOS runs.

## Ruling on each candidate

| candidate | file and line | ruling |
|---|---|---|
| AgentKit rule "Use `gh` for GitHub operations when needed" | `.fgos/instructions/outside/agentkit/development-rules.md:27`, pointed to by `AGENTS.md:551`. The same rule is in the machine's `~/projects/.claude/rules/development-rules.md`, section Tooling, which was in the context of the confined seat that wrote this report | **use** of `~/.config/gh` |
| `ak-*` skills that run `gh` | `.claude/skills/ak-github/SKILL.md:68` (`gh auth status`), `ak-git/SKILL.md:47`, `ak-vibe/SKILL.md:122`, `ak-issue-to-plan/SKILL.md:72`, `ak-review-pr/SKILL.md:55`, `ak-ship/references/ship-workflow.md:67`, `ak-fix/references/workflow-ci.md:13` (all under `.claude/skills/`) | **use** of `~/.config/gh` |
| `distill.mjs` accepting `ssh://` and `git@` sources | `core/skills/distill/scripts/distill.mjs:289` accepts them, `:297` prints the `git clone` to run, `:309` runs `git pull --ff-only` in the clone | not a use by itself: no loaded text names an ssh source. A source the owner adds with such a URL would read `~/.ssh` from a cage |
| `scripts/ci-external-consumer.sh` | `:339` skips the proof when `gh` is missing outside CI, `:370` runs `gh release download` | not a use by a wired path: it runs on GitHub runners (`.github/workflows/ci.yml:357`, `release-assets.yml:155`) and from the hand-run `scripts/git/p-release-checks.sh:74`; neither `verify` nor `release` in `.fgos/config.yaml` calls it. An agent running that script by hand in a cage would use `gh` |

Also found:

- `.claude/skills/ak-devops/references/gcloud-services.md:18` and `:21` tell the reader to run `gcloud compute ssh` and
  `gcloud compute scp`, which keep their key under `~/.ssh`. A **use** of `~/.ssh` by a loaded skill reference, not
  git over ssh.
- `scripts/previous-release-tag.mjs:67` runs `gh`; only the two external-consumer scripts and its own test call it.
- No `gh` and no `ssh` command in `core/`, `domains/`, `.githooks/`, `.claude/agents/`, `.claude/settings.json`, or in
  the executor, verify and release entries of `.fgos/config.yaml`.
- This repository's `origin` is an https URL.

## Not checked

- The real directories: nothing in them was listed or read.
- Skills, rules and hooks installed only under the owner's home, the global fgOS config, and other projects on this
  machine.
- Remote URLs of the reference clones under `upstreams/` (not tracked).
- Run logs: whether a confined seat has in fact run `gh` or `ssh`.
- The `ak-*` skills were searched by word, not read in full.

## Named debt for the closing report

Criterion 6 ends as "a use is recorded, nothing is hidden": confined heads and workers can still read `~/.ssh` and
`~/.config/gh`. Closing it means first removing or rewording the loaded `gh` instructions, which are AgentKit's text and
not fgOS's, or giving seats a GitHub route that does not read the owner's directory, and deciding the `gcloud compute
ssh` reference. Spec: `docs/platform/agent-confinement/spec.md` section 9.3.
