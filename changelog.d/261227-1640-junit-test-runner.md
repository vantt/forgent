# The Rust test runner of `fgos coding test` can be declared

- `verify.tests.rust.run`, `results: junit` and `report` let a project use a runner that writes JUnit XML, such as
  `cargo nextest run`. Doctests still run by `cargo test`, and a `cargo <name>` runner the machine lacks falls back to
  `cargo test`. Nothing changes without these keys.
