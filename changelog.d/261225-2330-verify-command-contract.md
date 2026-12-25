- Changed: a verify command (`capabilities.<capability>.verify`, `unitVerify`, a unit's `verify`, the gate) now gets
  `FGOS_VERIFY_BASE`, `FGOS_VERIFY_CHANGED_FILES` and `FGOS_VERIFY_REPORT`. A command that appends
  `{"testsRun": N}` lines to the report and ran 0 tests in total is no longer green. A command that writes nothing
  is judged by its exit code as before.
- Changed: `fgos coding test run` reports its count (Node runners through the same report, cargo from its result lines) and
  refuses `no-tests-declared` in a project with no test file and no Cargo workspace instead of passing.
