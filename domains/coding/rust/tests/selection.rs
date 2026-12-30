//! Test selection integration tests (added in phase 8), and the guard that keeps the core of test selection and
//! verify free of any one language.

use std::fs;
use std::path::Path;

/// The names of languages and of their tools, as whole words of a source.
const WORDS: [&str; 18] = [
    "rust",
    "cargo",
    "rustc",
    "rustfmt",
    "clippy",
    "nextest",
    "libtest",
    "sccache",
    "node",
    "nodejs",
    "npm",
    "javascript",
    "typescript",
    "mjs",
    "cjs",
    "python",
    "pytest",
    "golang",
];

/// The core files that still name one. Cleaning a file takes it off this list; no file is added to it.
const STILL_TO_CLEAN: [&str; 7] = [
    "cli.rs",
    "settings.rs",
    "test/changes.rs",
    "test/depmap.rs",
    "test/plan.rs",
    "test/run.rs",
    "test/select.rs",
];

/// The lower-cased words of `text`, split at every mark, `_` and case boundary.
fn words(text: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut lower = false;
    for c in text.chars() {
        if !c.is_alphanumeric() || (lower && c.is_uppercase()) {
            out.push(String::new());
        }
        lower = c.is_lowercase();
        if c.is_alphanumeric() {
            out.last_mut().unwrap().extend(c.to_lowercase());
        }
    }
    out
}

/// Every source of the core, relative to `src/`: the test selection without its adapters, and the verify beside it.
fn core_sources(src: &Path) -> Vec<String> {
    let mut out: Vec<String> = [
        "branch_point.rs",
        "checks.rs",
        "cli.rs",
        "settings.rs",
        "verify.rs",
    ]
    .map(str::to_owned)
    .to_vec();
    for entry in fs::read_dir(src.join("test")).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        if entry.file_type().unwrap().is_file() {
            out.push(format!("test/{name}"));
        } else {
            assert_eq!(
                name, "adapters",
                "a new directory of the core: read it here"
            );
        }
    }
    out.sort();
    out
}

#[test]
fn core_is_language_neutral() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let named: Vec<String> = core_sources(&src)
        .into_iter()
        .filter(|file| {
            let text = fs::read_to_string(src.join(file)).unwrap();
            // A source's own unit tests are not the core.
            let code = text
                .split("#[cfg(test)]\nmod tests")
                .next()
                .unwrap_or_default();
            words(code).iter().any(|w| WORDS.contains(&w.as_str()))
        })
        .collect();
    let new: Vec<&String> = named
        .iter()
        .filter(|f| !STILL_TO_CLEAN.contains(&f.as_str()))
        .collect();
    assert!(
        new.is_empty(),
        "the core names a language or its tool: {new:?}"
    );
    let clean: Vec<&str> = STILL_TO_CLEAN
        .into_iter()
        .filter(|f| !named.iter().any(|n| n == f))
        .collect();
    assert!(clean.is_empty(), "take these off STILL_TO_CLEAN: {clean:?}");
}
