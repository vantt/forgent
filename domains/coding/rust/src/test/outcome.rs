//! What a run says of each test: one identity, the same in every run (the one of the check report), and what was
//! listed but never answered.

use super::adapter::Unit;
use fgos_host_runtime::verify_contract::{TestIdentity, TestNames};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Passed,
    Failed,
    /// Passed only on the second run.
    Flaky,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestResult {
    pub test: TestIdentity,
    pub status: Status,
    /// What the test took, where the runner says.
    pub millis: Option<u64>,
}

impl TestResult {
    pub fn new(adapter: &str, suite: &str, classname: &str, name: &str, status: Status) -> Self {
        TestResult {
            test: TestIdentity {
                adapter: adapter.to_owned(),
                suite: suite.to_owned(),
                classname: classname.to_owned(),
                name: name.to_owned(),
            },
            status,
            millis: None,
        }
    }
}

/// The results by identity; two results with one identity are an error, never one test.
pub fn by_identity(results: &[TestResult]) -> Result<BTreeMap<TestIdentity, Status>, String> {
    let mut out = BTreeMap::new();
    for result in results {
        if out.insert(result.test.clone(), result.status).is_some() {
            let t = &result.test;
            return Err(format!(
                "two results name one test: {} {} {} {}",
                t.adapter, t.suite, t.classname, t.name
            ));
        }
    }
    Ok(out)
}

/// What `units` of `adapter` were to answer and did not: each listed test that is not ignored, else, where the tests
/// were not listed, the unit itself (with no name).
pub fn missing(
    adapter: &str,
    units: &[Unit],
    results: &BTreeMap<TestIdentity, Status>,
) -> Vec<TestIdentity> {
    let identity = |suite: &str, classname: &str, name: &str| TestIdentity {
        adapter: adapter.to_owned(),
        suite: suite.to_owned(),
        classname: classname.to_owned(),
        name: name.to_owned(),
    };
    let mut out = Vec::new();
    for unit in units {
        match &unit.tests {
            Some(tests) => out.extend(
                tests
                    .iter()
                    .filter(|t| !t.ignored)
                    .map(|t| identity(&unit.name, &t.classname, &t.name))
                    .filter(|test| !results.contains_key(test)),
            ),
            None => {
                if !results
                    .keys()
                    .any(|t| t.adapter == adapter && t.suite == unit.name)
                {
                    out.push(identity(&unit.name, "", ""));
                }
            }
        }
    }
    out
}

/// The failing, flaky and skipped names of `results`, as the check report lists them.
pub fn names(results: &BTreeMap<TestIdentity, Status>) -> TestNames {
    let of = |status| {
        results
            .iter()
            .filter(|(_, s)| **s == status)
            .map(|(t, _)| t.clone())
            .collect()
    };
    TestNames {
        failing: of(Status::Failed),
        flaky: of(Status::Flaky),
        skipped: of(Status::Skipped),
        ..TestNames::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test::adapter::ListedTest;

    #[test]
    fn two_results_with_one_identity_are_an_error_and_another_suite_is_another_test() {
        let a = TestResult::new("x", "one", "", "t", Status::Passed);
        let b = TestResult::new("x", "two", "", "t", Status::Failed);
        let both = by_identity(&[a.clone(), b]).unwrap();
        assert_eq!(both.len(), 2);
        assert_eq!(names(&both).failing.len(), 1);
        let error = by_identity(&[a.clone(), a]).unwrap_err();
        assert!(error.contains("one test"), "{error}");
    }

    #[test]
    fn missing_is_judged_per_test_where_names_were_listed_else_per_unit() {
        let listed = |name: &str, ignored| ListedTest {
            classname: String::new(),
            name: name.to_owned(),
            ignored,
        };
        let units = [
            Unit {
                name: "named".into(),
                tests: Some(vec![
                    listed("ran", false),
                    listed("gone", false),
                    listed("off", true),
                ]),
            },
            Unit {
                name: "answered".into(),
                tests: None,
            },
            Unit {
                name: "silent".into(),
                tests: None,
            },
        ];
        let results = by_identity(&[
            TestResult::new("x", "named", "", "ran", Status::Passed),
            TestResult::new("x", "answered", "", "any", Status::Passed),
        ])
        .unwrap();
        let gone: Vec<(String, String)> = missing("x", &units, &results)
            .into_iter()
            .map(|t| (t.suite, t.name))
            .collect();
        assert_eq!(
            gone,
            [
                ("named".to_owned(), "gone".to_owned()),
                ("silent".to_owned(), String::new())
            ]
        );
    }
}
