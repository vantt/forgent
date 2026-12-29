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

## What a red check means

A red check runs again at the merge base. It is trunk red only when it is red there with the same failing tests. Failing
test names are read from `cargo test` lines and Node TAP lines only. A red that names none (a compile error, a lint, a
shell script) cannot be compared and counts against the branch.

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
    land:
      - [check, clippy]
      - [build]
      - [tests]
```

A project with shell checks only, and no Cargo:

```yaml
verify:
  checks:
    - name: lint
      run: [./scripts/lint.sh]
    - name: tests
      run: [./scripts/test.sh]
  moments:
    land:
      - [lint]
      - [tests]
```

After a change, run `fgos coding verify` on a committed branch and read which checks ran and how long each took.
