//! The part of a JUnit XML report a test run needs: what each case says, how many ran and which failed. Runners
//! escape text, so a `<` outside a comment or CDATA section always opens a tag. A report that was not written to its
//! end (a suite or case still open) is no report: a cut file must not pass for the tests it still holds.

use super::outcome::Status;

/// What one report says.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub ran: u64,
    pub failed: Vec<String>,
    pub passed: Vec<String>,
    /// Every test case, skipped ones included.
    pub cases: Vec<Case>,
    /// A failure or error outside every test case (a suite hook): the report is red whatever its cases say.
    pub stray: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Case {
    /// The binary or file the case belongs to: its `classname`, else the suite it stands in.
    pub suite: String,
    pub name: String,
    /// The `classname` and `file` attributes, empty when absent.
    pub classname: String,
    pub file: String,
    /// The `time` attribute in milliseconds.
    pub millis: Option<u64>,
    /// A failure or error; it wins over a skip mark.
    pub failed: bool,
    pub skipped: bool,
    /// The runner marked it as passed only on a retry.
    pub flaky: bool,
}

impl Case {
    pub fn status(&self) -> Status {
        match (self.failed, self.skipped, self.flaky) {
            (true, _, _) => Status::Failed,
            (_, true, _) => Status::Skipped,
            (_, _, true) => Status::Flaky,
            _ => Status::Passed,
        }
    }
}

/// `None` when `xml` holds no `<testsuite` at all (not a report) or was cut.
pub fn read(xml: &str) -> Option<Report> {
    let mut report = Report::default();
    let mut seen_suite = false;
    let mut open: Vec<&str> = Vec::new();
    let mut case: Option<Case> = None;
    let mut suite = String::new();
    // A suite counts a failure or error.
    let mut counted_red = false;
    let mut rest = xml;
    while let Some(at) = rest.find('<') {
        rest = &rest[at..];
        let skipped = [("<!--", "-->"), ("<![CDATA[", "]]>")]
            .iter()
            .find(|(start, _)| rest.starts_with(start));
        if let Some((start, end)) = skipped {
            match skip_past(rest, start, end) {
                Some(after) if rest[start.len()..].contains(end) => rest = after,
                _ => return None,
            }
            continue;
        }
        let end = tag_end(rest)?;
        let tag = &rest[1..end];
        rest = &rest[end + 1..];
        let closing = tag.starts_with('/');
        let name = tag
            .trim_start_matches('/')
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or_default();
        if matches!(name, "testsuites" | "testsuite" | "testcase") {
            if closing {
                if open.pop() != Some(name) {
                    return None;
                }
            } else if !tag.ends_with('/') {
                open.push(name);
            }
        }
        match name {
            "testsuite" | "testsuites" => {
                seen_suite = true;
                counted_red |= ["failures", "errors"].iter().any(|key| {
                    !closing && attribute(tag, key).is_some_and(|n| n.parse() != Ok(0u64))
                });
                if name == "testsuite" && !closing {
                    suite = attribute(tag, "name").unwrap_or_default();
                }
            }
            "failure" | "error" if !closing => match &mut case {
                Some(case) => case.failed = true,
                None => report.stray = true,
            },
            "flakyFailure" | "flakyError" if !closing => {
                if let Some(case) = &mut case {
                    case.flaky = true;
                }
            }
            "skipped" if !closing => {
                if let Some(case) = &mut case {
                    case.skipped = true;
                }
            }
            "testcase" => {
                if !closing {
                    let classname = attribute(tag, "classname");
                    case = Some(Case {
                        suite: classname.clone().unwrap_or_else(|| suite.clone()),
                        name: attribute(tag, "name").unwrap_or_default(),
                        classname: classname.unwrap_or_default(),
                        file: attribute(tag, "file").unwrap_or_default(),
                        millis: attribute(tag, "time")
                            .and_then(|t| t.parse::<f64>().ok())
                            .filter(|t| t.is_finite() && *t >= 0.0)
                            .map(|t| (t * 1000.0).round() as u64),
                        failed: matches!(
                            attribute(tag, "status").as_deref(),
                            Some("failed" | "failure" | "error")
                        ),
                        ..Case::default()
                    });
                }
                if closing || tag.ends_with('/') {
                    let mut done = case.take()?;
                    done.skipped &= !done.failed;
                    done.flaky &= !done.failed;
                    if !done.skipped {
                        report.ran += 1;
                        if done.failed {
                            report.failed.push(done.name.clone());
                        } else {
                            report.passed.push(done.name.clone());
                        }
                    }
                    report.cases.push(done);
                }
            }
            _ => {}
        }
    }
    // A count no case shows is a failure of the report as a whole.
    report.stray |= counted_red && report.failed.is_empty();
    (seen_suite && open.is_empty() && rest.trim().is_empty()).then_some(report)
}

pub(crate) fn skip_past<'a>(rest: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let body = rest.strip_prefix(open)?;
    Some(body.find(close).map_or("", |at| &body[at + close.len()..]))
}

/// The index of the `>` that closes the tag `rest` starts with; one inside a quoted attribute does not.
pub(crate) fn tag_end(rest: &str) -> Option<usize> {
    let mut quote = None;
    for (at, c) in rest.char_indices() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '>' => return Some(at),
            None => {}
        }
    }
    None
}

fn attribute(tag: &str, name: &str) -> Option<String> {
    let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    let value = &tag[start..start + tag[start..].find('"')?];
    Some(
        value
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&amp;", "&"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_says_what_ran_and_what_failed_and_output_text_is_not_read_as_tags() {
        let xml = r#"<?xml version="1.0"?>
<testsuites name="nextest-run"><testsuite name="a::all">
  <testcase name="m::green" classname="a::all"/>
  <testcase name="m::red&lt;u8&gt;" classname="a::all"><failure type="x">boom</failure>
    <system-out><![CDATA[</testcase><testcase name="not_a_test"/>]]></system-out></testcase>
  <testcase name="m::off" classname="a::all"><skipped/></testcase>
</testsuite></testsuites>"#;
        let report = read(xml).unwrap();
        let cases: Vec<(&str, &str, bool, bool)> = report
            .cases
            .iter()
            .map(|c| (c.suite.as_str(), c.name.as_str(), c.failed, c.skipped))
            .collect();
        assert_eq!(
            cases,
            [
                ("a::all", "m::green", false, false),
                ("a::all", "m::red<u8>", true, false),
                ("a::all", "m::off", false, true),
            ]
        );
        assert_eq!(
            (report.ran, report.failed, report.passed),
            (
                2,
                vec!["m::red<u8>".to_owned()],
                vec!["m::green".to_owned()]
            )
        );
        assert_eq!(read("error: no tests"), None);
    }
}
