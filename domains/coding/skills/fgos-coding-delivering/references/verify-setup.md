# Setting up the pre-land verify of a project

For any project that uses fgOS, whatever its language. The tools read the project's configuration; this page says which
keys to set and when. `fgos config standard` prints every key with its meaning and default, and the file wins over this
page.

A project writes its values in `.fgos/config.yaml`, by hand or with
`fgos config set <key> <value> --reason "<why>"`. The verify keys decide what runs on the machine: they are read from
the trusted main checkout, so a branch cannot choose its own checks, and a confined head cannot change them.

## What runs

| Key | Default | Change it when |
|---|---|---|
| `startContext.languages` | detected from the project's marker files | the detection is wrong or finds nothing |
| `verify.checks` | `[]`: the default checks of the project's languages (Rust: check, clippy, build, affected tests) | the project has its own commands, or a language with no default checks. No default and no check is refused |
| `verify.moments.<name>` | none: the checks run one after another and stop at the first red one | cheap independent checks should report their reds together, ahead of the slow one; or another moment needs its own set |
| `verify.regenerate` | `null` | the project commits generated files: `run` rewrites them, `files` names them, `when` limits the trigger |

A check is a `name` and a `run` list of words, started with no shell. The word `{base}` becomes the merge base. A check
also gets `FGOS_VERIFY_BASE` (the same commit) and `FGOS_VERIFY_CHANGED_FILES` (a file listing the changed paths, one
per line): use them to check only what changed, and check everything when the list is empty or unreadable.

## How `fgos coding test` picks and runs tests

| Key | Default | Change it when |
|---|---|---|
| `verify.tests.node.run`, `.files`, `.weights` | no runner; `test/**/*.test.mjs`; no weights | the project has Node tests; weights leave tests that are costly and reached only through a dependency to the full run |
| `verify.tests.rust.run`, `.results`, `.report` | `cargo test`, `libtest` | the project runs another runner that writes JUnit XML |
| `verify.tests.rust.artifacts` | `{}` | a test starts, copies or loads a built artifact |
| `verify.tests.adapters.<name>.list`, `.run` | none | the project has tests of neither Rust nor Node: the two commands give it a result per test |
| `verify.tests.adapters.<name>.parallel` | three quarters of the machine's limit | one run of the adapter should run more or fewer tests at once |

## When each check runs

`fgos coding verify --moment <name>` runs one moment: `after-unit`, `after-phase`, `before-land` (the default; `land` is
its old name, still read) or `before-release`. The coding pack has an order for each (Rust: the changed tests, the
affected tests, check, clippy, build and affected tests, and the same with the whole suite); `verify.moments.<name>`
replaces it, and a project may write moments of its own. After a unit or a phase `--dirty` verifies the uncommitted
tree. Write `before-land` only once every machine that shares the project runs a release that reads it.

## What a red check means

A red check runs again at the merge base. It is trunk red only when it is red there with the same failing tests; any
other red is the branch's, and its author fixes it. Failing tests are read from the report each check writes to
`FGOS_VERIFY_REPORT`, never from its log: `fgos coding test run` writes it; a check of your own that should be compared
writes one JSON line naming its tests (`packages/host-runtime/rust/src/verify_contract.rs`). A plain `cargo test` writes
none, so its red counts against the branch. A red that names no failing test for all or part of its failure (a compile
error, a lint, a shell script, a crashed test process) is not run again and counts against the branch.

## The run at the merge base

| Key | Default | Change it when |
|---|---|---|
| `verify.branchPoint.cacheEnv` | `null`: what the project's languages compile into (Rust: `CARGO_TARGET_DIR`; Node: none) | another tool keeps compiled output in a directory an environment variable names: list the variables. `[]` keeps nothing between runs |
| `release.buildDirEnv` | `null`: `CARGO_TARGET_DIR` | the variables a gate points at the branch's own compile directories differ; the run at the merge base never takes them |
| `cleanup.branchPointCacheBudgetGb` | `20`, per variable | the kept directories are too big, or trimmed so often that runs start cold |

One verify at a time uses the kept directories; a second one runs cold. A check that runs a compiled binary it finds
there without compiling it first may run one made from another tree: compile first, or leave the variable out.

## Machine load

| Key | Default | Change it when |
|---|---|---|
| `release.gate.ceiling` | `1` | gates wait for each other and the machine has RAM and cores to spare |
| `release.gate.waitSec` | `null`: wait in line | a gate must fail instead of waiting |
| `release.gate.memoryPercent` | `60` | the ceiling goes up: keep ceiling times percent under 100 |
| `cleanup.*TargetBudgetGb`, `cleanup.diskFreeFloorGb` | see `fgos config standard` | build directories fill the disk, or are trimmed so often that builds start cold |

## Examples

A Cargo project can start with no `verify` section at all and get the default checks. To report the fast reds together:

```yaml
startContext:
  languages: [rust]
verify:
  moments:
    before-land:
      - [check, clippy]
      - [build]
      - [tests]
```

A project with shell checks only, and no Cargo, keeping one tool's cache:

```yaml
verify:
  branchPoint:
    cacheEnv: [TOOL_CACHE]
  checks:
    - name: lint
      run: [./scripts/lint.sh]
    - name: tests
      run: [./scripts/test.sh]
  moments:
    before-land:
      - [lint]
      - [tests]
```

After a change, run `fgos coding verify` on a committed branch and read which checks ran and how long each took.
