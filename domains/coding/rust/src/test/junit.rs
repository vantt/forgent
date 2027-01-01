//! The part of a JUnit XML report a test run needs: how many tests ran and which failed. Runners escape text, so a
//! `<` outside a comment or CDATA section always opens a tag.

/// What one report says.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub ran: u64,
    pub failed: Vec<String>,
    pub passed: Vec<String>,
    /// Every test case, skipped ones included.
    pub cases: Vec<Case>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Case {
    /// The binary or file the case belongs to: its `classname`, else the suite it stands in.
    pub suite: String,
    pub name: String,
    pub failed: bool,
    pub skipped: bool,
}

/// `None` when `xml` holds no `<testsuite` at all: not a report.
pub fn read(xml: &str) -> Option<Report> {
    let mut report = Report::default();
    let mut seen_suite = false;
    let mut case: Option<(String, String)> = None;
    let mut suite = String::new();
    let mut red = false;
    let mut skipped = false;
    let mut rest = xml;
    while let Some(at) = rest.find('<') {
        rest = &rest[at..];
        if let Some(after) =
            skip_past(rest, "<!--", "-->").or_else(|| skip_past(rest, "<![CDATA[", "]]>"))
        {
            rest = after;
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
        match name {
            "testsuite" | "testsuites" => {
                seen_suite = true;
                if name == "testsuite" && !closing {
                    suite = attribute(tag, "name").unwrap_or_default();
                }
            }
            "failure" | "error" if !closing => red = true,
            "skipped" if !closing => skipped = true,
            "testcase" => {
                if !closing {
                    case = Some((
                        attribute(tag, "classname").unwrap_or_else(|| suite.clone()),
                        attribute(tag, "name").unwrap_or_default(),
                    ));
                    (red, skipped) = (false, false);
                }
                if closing || tag.ends_with('/') {
                    let (suite, name) = case.take().unwrap_or_default();
                    if !skipped {
                        report.ran += 1;
                        if red {
                            report.failed.push(name.clone());
                        } else {
                            report.passed.push(name.clone());
                        }
                    }
                    report.cases.push(Case {
                        suite,
                        name,
                        failed: red && !skipped,
                        skipped,
                    });
                }
            }
            _ => {}
        }
    }
    seen_suite.then_some(report)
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
