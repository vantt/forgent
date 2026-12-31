//! The part of a JUnit XML report a test run needs: how many tests ran and which failed. Runners escape text, so a
//! `<` outside a comment or CDATA section always opens a tag.

/// What one report says.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub ran: u64,
    pub failed: Vec<String>,
    pub passed: Vec<String>,
}

/// `None` when `xml` holds no `<testsuite` at all: not a report.
pub fn read(xml: &str) -> Option<Report> {
    let mut report = Report::default();
    let mut seen_suite = false;
    let mut case: Option<String> = None;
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
            "testsuite" | "testsuites" => seen_suite = true,
            "failure" | "error" if !closing => red = true,
            "skipped" if !closing => skipped = true,
            "testcase" => {
                if !closing {
                    case = Some(attribute(tag, "name").unwrap_or_default());
                    (red, skipped) = (false, false);
                }
                if closing || tag.ends_with('/') {
                    let name = case.take().unwrap_or_default();
                    if !skipped {
                        report.ran += 1;
                        if red {
                            report.failed.push(name);
                        } else {
                            report.passed.push(name);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    seen_suite.then_some(report)
}

fn skip_past<'a>(rest: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let body = rest.strip_prefix(open)?;
    Some(body.find(close).map_or("", |at| &body[at + close.len()..]))
}

/// The index of the `>` that closes the tag `rest` starts with; one inside a quoted attribute does not.
fn tag_end(rest: &str) -> Option<usize> {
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
        assert_eq!(
            read(xml),
            Some(Report {
                ran: 2,
                failed: vec!["m::red<u8>".to_owned()],
                passed: vec!["m::green".to_owned()]
            })
        );
        assert_eq!(read("error: no tests"), None);
    }
}
