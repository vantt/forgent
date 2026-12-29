//! `--ref`: where a question comes from, checked in the caller's own checkout (its cwd worktree, or the
//! head's worktree from the envelope) because draft plans and discussions live on branches until they land.
//! Returns the ref with the branch and commit of that checkout.

use crate::facts::Facts;
use crate::record::Ref;
use crate::refusal::Refusal;
use std::path::Path;

fn invalid(value: &str, why: impl std::fmt::Display) -> Refusal {
    Refusal::new("ref-invalid", format!("{value:?}: {why}"))
}

/// A path segment of a ref: letters, digits, `.`, `_`, `-`, and not `.` or `..`.
fn segment(text: &str) -> bool {
    !text.is_empty()
        && text != "."
        && text != ".."
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_digit())
}

/// What a ref names, once its form is checked.
#[derive(Debug, PartialEq, Eq)]
enum Target<'a> {
    Discussion {
        topic: &'a str,
    },
    Plan {
        dir: &'a str,
        phase: Option<&'a str>,
    },
    Case {
        run_id: &'a str,
    },
    /// A work item, asked about by the human gate door, which checks the item exists before it asks.
    Work,
}

fn parse(value: &str) -> Result<Target<'_>, Refusal> {
    let form = "discussion:<topic>#Q<n>, plan:<dir>[#phase-<nn>], case:<runId>[#<gate>] or work:<id>[#<gate>]";
    let (kind, rest) = value
        .split_once(':')
        .ok_or_else(|| invalid(value, format!("not one of {form}")))?;
    let (name, anchor) = match rest.split_once('#') {
        Some((name, anchor)) => (name, Some(anchor)),
        None => (rest, None),
    };
    if !segment(name) {
        return Err(invalid(value, "the name is not one path segment"));
    }
    match kind {
        "discussion" => match anchor.and_then(|a| a.strip_prefix('Q')) {
            Some(n) if digits(n) => Ok(Target::Discussion { topic: name }),
            _ => Err(invalid(value, "a discussion ref ends in #Q<n>")),
        },
        "plan" => match anchor {
            None => Ok(Target::Plan {
                dir: name,
                phase: None,
            }),
            Some(a) => match a.strip_prefix("phase-") {
                Some(nn) if nn.len() == 2 && digits(nn) => Ok(Target::Plan {
                    dir: name,
                    phase: Some(nn),
                }),
                _ => Err(invalid(value, "a plan anchor is #phase-<nn>")),
            },
        },
        "case" => match anchor {
            Some(gate) if !segment(gate) => Err(invalid(value, "the gate is not one path segment")),
            _ => Ok(Target::Case { run_id: name }),
        },
        "work" => match anchor {
            Some(gate) if !segment(gate) => Err(invalid(value, "the gate is not one path segment")),
            _ => Ok(Target::Work),
        },
        _ => Err(invalid(value, format!("not one of {form}"))),
    }
}

fn exists(root: &Path, relative: &str) -> bool {
    root.join(relative).exists()
}

/// The topic of a discussion directory: the name after its `ds-<10 characters>-` id.
fn topic_of_dir(name: &str) -> &str {
    match name.strip_prefix("ds-") {
        Some(rest) if rest.len() > 11 && rest.as_bytes()[10] == b'-' => &rest[11..],
        _ => name,
    }
}

/// A discussion exists when a directory of that topic is under the convention rule's discussion root, with or
/// without its id.
fn discussion_exists(root: &Path, topic: &str) -> bool {
    let dir = fgos_convention::discussion_root();
    exists(root, &format!("{dir}/{topic}"))
        || std::fs::read_dir(root.join(dir)).is_ok_and(|entries| {
            entries
                .filter_map(Result::ok)
                .any(|entry| topic_of_dir(&entry.file_name().to_string_lossy()) == topic)
        })
}

fn phase_file_exists(root: &Path, dir: &str, nn: &str) -> bool {
    let prefix = format!("phase-{nn}");
    std::fs::read_dir(root.join("plans").join(dir))
        .map(|entries| {
            entries.filter_map(Result::ok).any(|entry| {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                name.starts_with(&prefix) && name.ends_with(".md")
            })
        })
        .unwrap_or(false)
}

/// The run-id prefix of the case ref the head request door mints for a window's own question.
const HEAD_WINDOW_PREFIX: &str = "head-window-";

/// Whether `origin` is a discussion ref of a discussion of the caller's own, recorded on the discussion branch the
/// caller's own checkout `root` is on: the discussion that branch (`discussion/<dir>`) names, or one a holder of
/// `roles` claims. The ref names it by its directory name or by that directory's topic. A discussion that merely exists
/// in the checkout (landed on main earlier) is not the caller's own, and neither is another id with the same topic.
pub fn is_own_discussion(facts: &dyn Facts, root: &Path, origin: &Ref, roles: &[String]) -> bool {
    let Ok(Target::Discussion { topic }) = parse(&origin.value) else {
        return false;
    };
    let Ok((branch, _)) = facts.checkout_head(root) else {
        return false;
    };
    let names = |dir: &str| dir == topic || topic_of_dir(dir) == topic;
    origin.branch == branch
        && branch.strip_prefix("discussion/").is_some_and(|dir| {
            names(dir)
                || facts
                    .claimed_discussions(root, roles)
                    .iter()
                    .any(|claimed| names(claimed))
        })
}

/// Checks `value` against the four forms and against the files of the checkout `root`:
/// `plans/discussions/ds-<id>-<topic>/`, `plans/<dir>/plan.md` (and its `phase-<nn>-*.md`), or the case run directory
/// `.fgos/workflow-runs/<runId>`. A `work:` ref is checked on form only: the Work view is not a file of the checkout,
/// and the human gate door, its only asker, checks the item before it asks.
pub fn check(facts: &dyn Facts, root: &Path, value: &str) -> Result<Ref, Refusal> {
    let found = match parse(value)? {
        Target::Discussion { topic } => discussion_exists(root, topic),
        Target::Plan { dir, phase: None } => exists(root, &format!("plans/{dir}/plan.md")),
        Target::Plan {
            dir,
            phase: Some(nn),
        } => exists(root, &format!("plans/{dir}/plan.md")) && phase_file_exists(root, dir, nn),
        // A request window's own ref: the request door mints `case:head-window-<request id>` for the question a
        // head's request files, so no run directory exists to check it against.
        Target::Case { run_id } if run_id.starts_with(HEAD_WINDOW_PREFIX) => true,
        Target::Case { run_id } => exists(root, &format!(".fgos/workflow-runs/{run_id}")),
        Target::Work => true,
    };
    if !found {
        return Err(invalid(
            value,
            format!("not found in the checkout {}", root.display()),
        ));
    }
    let (branch, commit) = facts
        .checkout_head(root)
        .map_err(|why| invalid(value, why))?;
    Ok(Ref {
        value: value.to_owned(),
        branch,
        commit,
    })
}

#[cfg(test)]
mod tests {
    use super::{parse, Target};

    #[test]
    fn a_work_ref_is_an_id_with_an_optional_gate_each_one_path_segment() {
        for good in [
            "work:tsk-1",
            "work:tsk-1#contextApprove",
            "work:p-abc.2#merge",
        ] {
            assert_eq!(parse(good).map_err(|r| r.code), Ok(Target::Work), "{good}");
        }
        for bad in [
            "work:",
            "work:a/b",
            "work:..",
            "work:tsk-1#",
            "work:tsk-1#a/b",
        ] {
            assert_eq!(
                parse(bad).map_err(|r| r.code),
                Err("ref-invalid".to_owned()),
                "{bad}"
            );
        }
    }
}
