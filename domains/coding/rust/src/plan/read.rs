//! The reading of a plan's text, shared by every rule: the frontmatter (through `fgos-yaml-doc`), the named sections,
//! the phase table, the Unattended run section, the Authority map, a parked phase's line and a phase file's steps.
//! The statuses, columns, lanes and fast-lane limits are the plan vocabulary
//! (`packages/supervision/contracts/plan-vocabulary.v1.json`), embedded; the supervisor's own reader
//! (`packages/supervision/rust/src/portfolio.rs`) reads the same vocabulary and the same table shape.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const VOCABULARY_JSON: &str =
    include_str!("../../../../../packages/supervision/contracts/plan-vocabulary.v1.json");

/// The plan vocabulary, as the plan check needs it.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vocabulary {
    pub statuses: Vec<String>,
    pub phase_statuses: Vec<String>,
    pub table_columns: Vec<String>,
    /// The known columns a table may omit (`wave`).
    pub optional_columns: Vec<String>,
    pub lanes: Vec<String>,
    pub fast_lane: FastLaneLimits,
}

/// The smallness limits of a `lane: fast` plan.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FastLaneLimits {
    pub max_phases: usize,
    pub max_files: usize,
    pub guarded: Vec<String>,
}

/// The embedded vocabulary.
pub fn vocabulary() -> &'static Vocabulary {
    static VOCABULARY: OnceLock<Vocabulary> = OnceLock::new();
    VOCABULARY.get_or_init(|| {
        serde_json::from_str(VOCABULARY_JSON).expect("plan-vocabulary.v1.json is the vocabulary")
    })
}

/// A plan file split at its leading `---` block: the block's YAML source and the body after it. `None` when the text
/// opens with no closed block.
pub fn split_frontmatter(text: &str) -> Option<(&str, &str)> {
    let rest = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))?;
    let mut at = 0;
    while let Some(found) = rest[at..].find('\n') {
        let newline = at + found;
        let line_start = newline + 1;
        let after = &rest[line_start..];
        let closes = after
            .strip_prefix("---\n")
            .or_else(|| after.strip_prefix("---\r\n"));
        if let Some(body) = closes {
            let source = &rest[..newline];
            return Some((source.strip_suffix('\r').unwrap_or(source), body));
        }
        at = line_start;
    }
    None
}

/// The frontmatter of `text` parsed as a JSON object, and the body. No block, or an empty one, is an empty object; a
/// block the YAML door refuses, or one that is not a mapping, is the refusal's text.
pub fn read_frontmatter(
    text: &str,
    file: &str,
) -> Result<(serde_json::Map<String, serde_json::Value>, String), String> {
    let Some((source, body)) = split_frontmatter(text) else {
        return Ok((serde_json::Map::new(), text.to_owned()));
    };
    let parsed = fgos_yaml_doc::parse(source.as_bytes(), fgos_yaml_doc::Profile::Tool, file)
        .map_err(|refusal| refusal.to_string())?;
    match parsed.value().to_json() {
        serde_json::Value::Null => Ok((serde_json::Map::new(), body.to_owned())),
        serde_json::Value::Object(map) => Ok((map, body.to_owned())),
        _ => Err(format!(
            "{file}: frontmatter-not-a-mapping (line 2, column 1)"
        )),
    }
}

/// The lines of `text`, split at `\n` with a trailing `\r` dropped.
pub fn lines(text: &str) -> Vec<&str> {
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

/// The level of a markdown heading line (`#` to `######` then whitespace); 0 for any other line.
pub fn heading_level(line: &str) -> usize {
    let hashes = line.bytes().take_while(|b| *b == b'#').count();
    let next = line[hashes..].chars().next();
    if (1..=6).contains(&hashes) && next.is_some_and(char::is_whitespace) {
        hashes
    } else {
        0
    }
}

/// The text of a heading line after its hashes, trimmed; `None` for a line that is not a heading.
pub fn heading_text(line: &str) -> Option<&str> {
    let level = heading_level(line);
    (level > 0).then(|| line[level..].trim())
}

/// Whether `line` is a heading whose whole text is `name`, case ignored.
pub fn heading_named(line: &str, name: &str) -> bool {
    heading_text(line).is_some_and(|text| text.eq_ignore_ascii_case(name))
}

/// Whether `hay` holds `needle`, ASCII case ignored.
pub fn contains_ci(hay: &str, needle: &str) -> bool {
    find_ci(hay, needle, 0).is_some()
}

/// The first byte index at or after `from` where `needle` starts in `hay`, ASCII case ignored.
pub fn find_ci(hay: &str, needle: &str, from: usize) -> Option<usize> {
    let hay_bytes = hay.as_bytes();
    let needle = needle.as_bytes();
    if needle.is_empty() || hay_bytes.len() < needle.len() {
        return None;
    }
    (from..=hay_bytes.len() - needle.len())
        .find(|&i| hay_bytes[i..i + needle.len()].eq_ignore_ascii_case(needle))
}

/// A word character of a regular expression's `\b`: an ASCII letter, digit or `_`.
pub fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Whether the byte index `at` of `text` is preceded by no word character.
pub fn word_starts(text: &str, at: usize) -> bool {
    !text[..at].chars().next_back().is_some_and(is_word)
}

/// Whether the byte index `at` of `text` is followed by no word character.
pub fn word_ends(text: &str, at: usize) -> bool {
    !text[at..].chars().next().is_some_and(is_word)
}

/// Whether `hay` holds `word` as a whole word, ASCII case ignored.
pub fn has_word_ci(hay: &str, word: &str) -> bool {
    let mut from = 0;
    while let Some(at) = find_ci(hay, word, from) {
        if word_starts(hay, at) && word_ends(hay, at + word.len()) {
            return true;
        }
        from = at + 1;
    }
    false
}

/// The lines of `text`, every line inside a fenced code block (``` or ~~~, up to three leading spaces) blanked: a
/// fence holds no heading and no criterion.
pub fn without_fences(text: &str) -> Vec<&str> {
    let mut fence: Option<(char, usize)> = None;
    lines(text)
        .into_iter()
        .map(|line| {
            let mark = fence_mark(line);
            if let Some((ch, len)) = fence {
                if mark.is_some_and(|(c, l)| c == ch && l >= len) {
                    fence = None;
                }
                return "";
            }
            if mark.is_some() {
                fence = mark;
                return "";
            }
            line
        })
        .collect()
}

/// The fence a line opens or closes: its character and run length, after at most three whitespace characters.
fn fence_mark(line: &str) -> Option<(char, usize)> {
    let lead = line.chars().take_while(|c| c.is_whitespace()).count();
    if lead > 3 {
        return None;
    }
    let rest: String = line.chars().skip(lead).collect();
    let ch = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let run = rest.chars().take_while(|c| *c == ch).count();
    (run >= 3).then_some((ch, run))
}

/// The lines under the heading at `start` up to the next heading of the same or a higher level.
pub fn body_under<'a>(lines: &[&'a str], start: usize) -> Vec<&'a str> {
    let level = heading_level(lines[start]);
    let end = (start + 1..lines.len())
        .find(|&i| {
            let l = heading_level(lines[i]);
            l > 0 && l <= level
        })
        .unwrap_or(lines.len());
    lines[start + 1..end].to_vec()
}

/// The named sections a contract plan carries, each with the words a heading of it holds.
pub const PLAN_SECTIONS: [(&str, &[&str]); 6] = [
    ("outcome", &["outcome", "goal"]),
    ("acceptance criteria", &["acceptance"]),
    ("non-goals", &["non-goals", "nongoals"]),
    ("phases", &["phases"]),
    ("owner questions", &["owner questions"]),
    ("risks and rollback", &["risk"]),
];

/// Whether a heading line of `body` names the plan section `name`.
pub fn has_section(body: &str, name: &str) -> bool {
    let Some((_, words)) = PLAN_SECTIONS.iter().find(|(n, _)| *n == name) else {
        return false;
    };
    lines(body)
        .into_iter()
        .filter(|line| heading_level(line) > 0)
        .any(|line| words.iter().any(|word| contains_ci(line, word)))
}

/// The plan section a heading line names: of the sections whose words it holds, the one with the longest word, so
/// "Non-goals" names non-goals although it also holds "goal".
fn section_of(line: &str) -> Option<&'static str> {
    PLAN_SECTIONS
        .iter()
        .flat_map(|(name, words)| words.iter().map(move |word| (*name, word.len(), *word)))
        .filter(|(_, _, word)| contains_ci(line, word))
        .max_by_key(|(_, len, _)| *len)
        .map(|(name, _, _)| name)
}

/// The text under the first heading of `body` that names section `name` (outside a fence), trimmed; empty when none.
pub fn section_text(body: &str, name: &str) -> String {
    let raw = lines(body);
    let plain = without_fences(body);
    let Some(start) = plain
        .iter()
        .position(|l| heading_level(l) > 0 && section_of(l) == Some(name))
    else {
        return String::new();
    };
    let end = start + 1 + body_under(&plain, start).len();
    raw[start + 1..end].join("\n").trim().to_owned()
}

/// What a plan means to reach and to leave out: the text of its Outcome and Non-goals sections.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Intent {
    pub outcome: String,
    pub non_goals: String,
}

/// The intent of a plan whose body (after the frontmatter) is `body`.
pub fn intent(body: &str) -> Intent {
    Intent {
        outcome: section_text(body, "outcome"),
        non_goals: section_text(body, "non-goals"),
    }
}

/// The lines under the Acceptance criteria heading of `body`; `None` when there is none.
pub fn acceptance_lines(body: &str) -> Option<Vec<&str>> {
    let lines = without_fences(body);
    let start = lines
        .iter()
        .position(|l| heading_level(l) > 0 && contains_ci(l, "acceptance"))?;
    Some(body_under(&lines, start))
}

/// The Unattended run section: every line under its heading, and the lines of each named subsection inside it.
pub struct UnattendedRun<'a> {
    pub host_steps: Option<Vec<&'a str>>,
    pub beyond_the_rule: Option<Vec<&'a str>>,
}

/// The Unattended run section of `body` (the heading of exactly that name, outside a fence); `None` when absent.
pub fn unattended_run(body: &str) -> Option<UnattendedRun<'_>> {
    let lines = without_fences(body);
    let start = lines
        .iter()
        .position(|l| heading_named(l, "Unattended run"))?;
    let inside = body_under(&lines, start);
    let sub = |name: &str| {
        inside
            .iter()
            .position(|l| heading_named(l, name))
            .map(|at| body_under(&inside, at))
    };
    Some(UnattendedRun {
        host_steps: sub("Host steps"),
        beyond_the_rule: sub("Beyond the rule"),
    })
}

/// The Reality check section: what each labelled line says (with the lines that continue it), the rows of the
/// finding table and whether a paragraph of its own says `None.`.
#[derive(Debug, Default)]
pub struct RealityCheck {
    pub reader: String,
    pub worst_case: String,
    pub not_checked: String,
    pub findings: Vec<Vec<String>>,
    pub none_found: bool,
}

/// The Reality check section of `body` (the heading of exactly that name, outside a fence); `None` when absent.
pub fn reality_check(body: &str) -> Option<RealityCheck> {
    let lines = without_fences(body);
    let start = lines
        .iter()
        .position(|l| heading_named(l, "Reality check"))?;
    let inside = body_under(&lines, start);
    let mut out = RealityCheck {
        findings: table_and_prose(&inside).0,
        ..RealityCheck::default()
    };
    // The label whose paragraph is being read, and whether the line starts a paragraph.
    let (mut label, mut opens) = (None, true);
    for line in inside {
        let text = plain(line);
        if text.is_empty() || text.starts_with('|') || heading_level(line) > 0 {
            (label, opens) = (None, true);
            continue;
        }
        let labelled = ["Reader:", "Worst case:", "Not checked:"]
            .iter()
            .enumerate()
            .find_map(|(at, name)| text.strip_prefix(name).map(|rest| (at, rest)));
        let said = match labelled {
            Some((at, rest)) => {
                label = Some(at);
                rest
            }
            None => {
                if label.is_none() && opens {
                    out.none_found |= starts_with_none(std::slice::from_ref(&text));
                }
                text.as_str()
            }
        };
        opens = false;
        let field = match label {
            Some(0) => &mut out.reader,
            Some(1) => &mut out.worst_case,
            Some(2) => &mut out.not_checked,
            _ => continue,
        };
        let joined = format!("{field} {}", said.trim());
        *field = joined.trim().to_owned();
    }
    Some(out)
}

/// The lines of the Authority map section of `body`: from its heading to the next heading; `None` when absent.
pub fn authority_map_lines(body: &str) -> Option<Vec<&str>> {
    let lines = lines(body);
    let start = lines
        .iter()
        .position(|l| heading_level(l) > 0 && contains_ci(l, "authority map"))?;
    let rest = &lines[start + 1..];
    let end = rest
        .iter()
        .position(|l| heading_level(l) > 0)
        .unwrap_or(rest.len());
    Some(rest[..end].to_vec())
}

/// The cells of one markdown table line: the outer pipes dropped, split at each pipe not escaped, each trimmed.
pub fn cells(line: &str) -> Vec<String> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let line = line.strip_suffix('|').unwrap_or(line);
    let mut out = Vec::new();
    let mut cell = String::new();
    let mut prev = None;
    for c in line.chars() {
        if c == '|' && prev != Some('\\') {
            out.push(cell.trim().to_owned());
            cell.clear();
        } else {
            cell.push(c);
        }
        prev = Some(c);
    }
    out.push(cell.trim().to_owned());
    out
}

/// A cell with each markdown link replaced by its text.
fn link_texts(cell: &str) -> String {
    let mut out = String::new();
    let mut rest = cell;
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        let linked = after.find(']').and_then(|close| {
            let text = &after[..close];
            if text.contains('[') {
                return None;
            }
            let tail = after[close + 1..].strip_prefix('(')?;
            let end = tail.find(')')?;
            Some((text, &tail[end + 1..]))
        });
        match linked {
            Some((text, tail)) => {
                out.push_str(&rest[..open]);
                out.push_str(text);
                rest = tail;
            }
            None => {
                out.push_str(&rest[..=open]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A cell as plain text: link texts kept, backticks and asterisks dropped, trimmed.
pub fn plain(cell: &str) -> String {
    link_texts(cell)
        .chars()
        .filter(|c| *c != '`' && *c != '*')
        .collect::<String>()
        .trim()
        .to_owned()
}

/// The ids of a depends-on cell: split at `,` or `;`, with `-`, `none`, `—` and `n/a` meaning none.
pub fn id_list(cell: &str) -> Vec<String> {
    plain(cell)
        .split([',', ';'])
        .map(str::trim)
        .filter(|s| {
            !s.is_empty()
                && !["-", "none", "—", "n/a"]
                    .iter()
                    .any(|none| s.eq_ignore_ascii_case(none))
        })
        .map(str::to_owned)
        .collect()
}

/// Whether a footprint cell names at least one entry (entries split at `,` or `<br>`).
pub fn has_entries(cell: &str) -> bool {
    let lower = cell.to_ascii_lowercase();
    let mut parts = vec![String::new()];
    let mut rest = lower.as_str();
    while let Some(c) = rest.chars().next() {
        if c == ',' {
            parts.push(String::new());
            rest = &rest[1..];
            continue;
        }
        if let Some(tag) = br_tag(rest) {
            parts.push(String::new());
            rest = &rest[tag..];
            continue;
        }
        parts.last_mut().expect("one part").push(c);
        rest = &rest[c.len_utf8()..];
    }
    parts.iter().any(|p| !p.trim().is_empty())
}

/// The byte length of a `<br>`, `<br/>` or `<br />` tag at the start of `text`.
fn br_tag(text: &str) -> Option<usize> {
    let rest = text.strip_prefix("<br")?;
    let spaces = rest.len() - rest.trim_start().len();
    let rest = &rest[spaces..];
    let slash = usize::from(rest.starts_with('/'));
    rest[slash..]
        .starts_with('>')
        .then_some(3 + spaces + slash + 1)
}

/// The one table of `body` whose header names a footprint column.
pub enum PhaseTable {
    None,
    /// Several tables have a footprint column.
    Ambiguous(usize),
    One {
        /// Header cells, lower-cased with every character outside `a-z` dropped.
        header: Vec<String>,
        rows: Vec<Vec<String>>,
    },
}

/// The phase table of `body`.
pub fn phase_table(body: &str) -> PhaseTable {
    let lines = lines(body);
    let mut found = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if !lines[i].trim_start().starts_with('|') {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < lines.len() && lines[j].trim_start().starts_with('|') {
            j += 1;
        }
        let header: Vec<String> = cells(lines[i])
            .iter()
            .map(|h| {
                h.to_lowercase()
                    .chars()
                    .filter(char::is_ascii_lowercase)
                    .collect()
            })
            .collect();
        if header.iter().any(|h| h == "footprint") {
            let rows = lines[i..j].iter().skip(2).map(|l| cells(l)).collect();
            found.push((header, rows));
        }
        i = j + 1;
    }
    match found.len() {
        0 => PhaseTable::None,
        1 => {
            let (header, rows) = found.remove(0);
            PhaseTable::One { header, rows }
        }
        n => PhaseTable::Ambiguous(n),
    }
}

/// One row of a phase table, read one way for every rule.
pub struct PhaseRow {
    pub id: String,
    /// Lower-cased.
    pub status: String,
    /// The phase file the title cell links to.
    pub file: Option<String>,
}

/// The cell of `row` under the column `name`, empty when the column or the cell is missing.
pub fn column<'a>(header: &[String], row: &'a [String], name: &str) -> &'a str {
    header
        .iter()
        .position(|h| h == name)
        .and_then(|at| row.get(at))
        .map_or("", String::as_str)
}

/// The id, status and linked phase file of each row.
pub fn phase_rows(header: &[String], rows: &[Vec<String>]) -> Vec<PhaseRow> {
    rows.iter()
        .map(|row| PhaseRow {
            id: plain(column(header, row, "id")),
            status: plain(column(header, row, "status")).to_lowercase(),
            file: link_target(column(header, row, "title")),
        })
        .collect()
}

/// The target of the first markdown link of a cell whose target holds no whitespace.
fn link_target(cell: &str) -> Option<String> {
    let mut from = 0;
    while let Some(at) = cell[from..].find("](") {
        let start = from + at + 2;
        let target: String = cell[start..]
            .chars()
            .take_while(|c| *c != ')' && !c.is_whitespace())
            .collect();
        if !target.is_empty() && cell[start + target.len()..].starts_with(')') {
            return Some(target);
        }
        from = start;
    }
    None
}

/// The first non-blank line after the first H1 of a phase file, trimmed; empty when there is none.
pub fn first_line_after_h1(text: &str) -> String {
    let lines = lines(text);
    let Some(h1) = lines.iter().position(|l| l.starts_with("# ")) else {
        return String::new();
    };
    lines[h1 + 1..]
        .iter()
        .find(|l| !l.trim().is_empty())
        .map(|l| l.trim().to_owned())
        .unwrap_or_default()
}

/// Whether `line` is `Parked: <reason>; lifts: <who>`.
pub fn is_parked_line(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("Parked:") else {
        return false;
    };
    rest.match_indices(';').any(|(at, _)| {
        !rest[..at].trim().is_empty()
            && rest[at + 1..]
                .trim_start()
                .strip_prefix("lifts:")
                .is_some_and(|who| !who.trim().is_empty())
    })
}

/// The top-level numbered steps under a phase file's `## Steps` heading (fenced code and indented lines do not
/// count).
pub fn count_steps(text: &str) -> usize {
    let mut in_steps = false;
    let mut fenced = false;
    let mut count = 0;
    for line in lines(text) {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if heading_level(line) == 2 && line.starts_with("##") {
            in_steps = heading_named(line, "Steps");
            continue;
        }
        if in_steps && numbered_item(line) {
            count += 1;
        }
    }
    count
}

/// Whether `line` opens with digits, a `.` and whitespace.
fn numbered_item(line: &str) -> bool {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    digits > 0
        && line[digits..]
            .strip_prefix('.')
            .and_then(|rest| rest.chars().next())
            .is_some_and(char::is_whitespace)
}

/// The text of a top-level list item line (`1.`, `1)`, `-`, `*` or `+`, then whitespace); `None` for any other line.
pub fn top_level_item(line: &str) -> Option<&str> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let rest = if digits > 0 {
        line[digits..]
            .strip_prefix('.')
            .or_else(|| line[digits..].strip_prefix(')'))?
    } else {
        line.strip_prefix(['-', '*', '+'])?
    };
    rest.starts_with(char::is_whitespace)
        .then(|| rest.trim_start())
}

/// The table rows of `lines` (header and separator dropped) and the trimmed prose lines that are not blank.
pub fn table_and_prose(lines: &[&str]) -> (Vec<Vec<String>>, Vec<String>) {
    let rows: Vec<Vec<String>> = lines
        .iter()
        .filter(|l| l.trim_start().starts_with('|'))
        .map(|l| cells(l))
        .collect();
    let prose = lines
        .iter()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('|'))
        .map(str::to_owned)
        .collect();
    (rows.into_iter().skip(2).collect(), prose)
}

/// Whether the first prose line opens with the word `None.` (or `None`); text after it explains the answer.
pub fn starts_with_none(prose: &[String]) -> bool {
    let first = prose
        .first()
        .map(|l| l.replace(['`', '*'], ""))
        .unwrap_or_default();
    let word = first.split(char::is_whitespace).next().unwrap_or_default();
    word.eq_ignore_ascii_case("none") || word.eq_ignore_ascii_case("none.")
}

/// The tokens a Model row cell names: each backticked span when it has any, else its plain text split at `,` or
/// `;`, each trimmed.
pub fn model_row_tokens(cell: &str) -> Vec<String> {
    if cell.contains('`') {
        cell.split('`')
            .skip(1)
            .step_by(2)
            .zip(cell.split('`').skip(2).step_by(2))
            .map(|(span, _)| span.trim().to_owned())
            .collect()
    } else {
        plain(cell)
            .split([',', ';'])
            .map(|s| s.trim().to_owned())
            .collect()
    }
}
