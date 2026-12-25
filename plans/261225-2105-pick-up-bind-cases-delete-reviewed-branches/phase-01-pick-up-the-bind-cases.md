# Phase 1: Pick up the bind cases

Capability: `code:implement`. Implements D2 and D4 of
`plans/discussions/ds-q6kga54hr6-discover-p-ze62ygxmgw/DISCUSSION.md`; acceptance criterion 3. Runs on fg-server2, the
only machine that holds the branch.

## Inputs

- `plan.md` of this directory, Approach.
- The old file: `git show ea9b79ea77faf931557da84651b94af3fbd9d184:packages/execution/contracts/bind.v1.json`.
- Today's file, `packages/execution/contracts/bind.v1.json`, and its replay, `packages/execution/rust/tests/golden_bind.rs`.
- `plans/261115-2328-execution-read-door/reports/erd-p09-retired-tests.md`: which broader case was said to own each
  retired test.
- `packages/seat-binding/contracts/seat-binding.golden.v1.json`: ranking rules proven one layer below.
- `packages/execution/contracts/decide.v1.json` and `packages/execution/rust/tests/golden_decide.rs`: refusals proven there.

## Files it may write

- `packages/execution/contracts/bind.v1.json`
- `plans/261225-2105-pick-up-bind-cases-delete-reviewed-branches/bind-case-results.tsv`

## Steps

1. List the names in the old file that today's file lacks. There are 41; two of them are `retired` by `9702daec00`
   (named in the plan's Approach).
2. Judge each of the other 39. It is `proven` only when a named test on main would turn red if the rule this case
   states were broken; the same area or a similar name is not enough. A ranking rule already proven in the seat-binding
   file is proven there, unless the case shows how the bind passes it on. Otherwise it is `added`. When in doubt, add.
3. Copy each `added` case as it is, byte for byte, next to the cases of its kind in `vectors`. Change no existing case.
4. Run the replay, red first. Checkouts can share one build directory, and then the test can read another checkout's
   file or link its code, so the replay gets an empty build directory of its own. Change one `expect` of an added case,
   run the `cargo test` command of Verify and see that case named as different; restore it and run the command again. No
   red means the wrong file was read. All 39 passed on 2026-12-25. If one is red now, find the commit that changed the rule: a deliberate
   change makes the case `retired` with that commit; otherwise it is a fault, so leave the case out, open a backlog row
   (`fgos backlog add`) and record the case as `fault` with the row id.
5. Write `bind-case-results.tsv`: a header line `name<TAB>result<TAB>evidence`, then one row for each of the 41 names.
   Evidence is `golden_bind.rs` for `added`; `<file>::<case or test name>`, spelt as in that file, for `proven`; the
   commit or decision for `retired`; the row id for `fault`.

## Verify

```bash
python3 - <<'PY'
import json, os, subprocess
old = json.loads(subprocess.check_output(["git", "show",
    "ea9b79ea77faf931557da84651b94af3fbd9d184:packages/execution/contracts/bind.v1.json"]))
point = subprocess.check_output(["git", "merge-base", "HEAD", "origin/main"], text=True).strip()
base = json.loads(subprocess.check_output(["git", "show", point + ":packages/execution/contracts/bind.v1.json"]))
now = json.load(open("packages/execution/contracts/bind.v1.json"))
old_by = {v["name"]: v for v in old["vectors"]}
now_by = {v["name"]: v for v in now["vectors"]}
assert len(now_by) == len(now["vectors"]), "a name appears twice"
for v in base["vectors"]:
    assert now_by.get(v["name"]) == v, "an existing case changed: " + v["name"]
missing = set(old_by) - {v["name"] for v in base["vectors"]}
rows = [l.rstrip("\n").split("\t") for l in open("plans/261225-2105-pick-up-bind-cases-delete-reviewed-branches/bind-case-results.tsv")][1:]
assert len(missing) == 41 and len(rows) == 41 and {r[0] for r in rows} == missing
for name, result, evidence in rows:
    assert result in ("added", "proven", "retired", "fault") and evidence.strip(), name
    assert (result == "added") == (name in now_by), name
    assert result != "added" or now_by[name] == old_by[name], name
    if result == "proven":
        path, _, test = evidence.partition("::")
        assert test and os.path.isfile(path) and test in open(path).read(), name
print("41 names, one result each")
PY
CARGO_TARGET_DIR="$(mktemp -d)" cargo test -p fgos-execution --test all golden_
fgos coding test run --base <branch point>
```

The first command runs on the phase branch before it lands. The worker runs the affected tests (the last line); the
lead's own route is `fgos coding verify --base origin/main --worktree <path>`.

Pass: the script prints its line and the tests are green. The reviewer reads the test named in every `proven` row.

Then the lead runs the pre-land verification of `domains/coding/AGENTS.md` and lands the plan branch.

## Rollback

Revert the commit.
