//! The argv window: one validator for every `fgos` argv a head sends over its request socket.
//!
//! [`plan`] reads the argv, applies the refusals no persona can lift (a flag that moves the root, the cwd or the
//! environment; a word that is not an `fgos` verb; a `config patch` that touches a grant, confinement or release key),
//! asks the permission table, and answers with what to do: run the argv on the host (`allow`), file an owner question
//! that carries it (`ask`), or refuse. It runs nothing: the run supervisor execs the host `fgos` with the returned
//! argv, no shell and no Node hop. [`read_answer`] reads the host's answer back.

#[cfg(unix)]
use std::path::Component;
use std::path::Path;

use serde_json::Value;

use crate::permissions::{self, Decision, Policy, Rule};

/// Most words one argv may hold, and the longest one word.
const MAX_WORDS: usize = 64;
const MAX_WORD_BYTES: usize = 8192;
/// The largest `config patch` file the window reads before the call (the config's own input limit is smaller).
#[cfg(unix)]
const MAX_PATCH_BYTES: u64 = 1 << 20;
/// A reply frame holds 65536 bytes with its own envelope; a host answer over this is refused, not lost.
pub const ANSWER_MAX_BYTES: usize = 60_000;

/// Programs that are never an `fgos` verb: shells, interpreters and the usual raw commands. A first word naming one
/// is refused before the table is asked, so raw shell can never become a row.
const NOT_VERBS: &[&str] = &[
    "fgos", "sh", "bash", "zsh", "dash", "fish", "env", "sudo", "su", "exec", "eval", "node",
    "python", "python3", "perl", "ruby", "npm", "npx", "cargo", "rm", "mv", "cp", "cat", "curl",
    "wget", "ssh", "scp", "xargs", "nohup", "tmux", "herdr", "chmod", "chown", "dd", "kill",
    "pkill",
];

/// What to do with an argv.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Planned {
    /// Run the host `fgos` with exactly this argv (`--json` included).
    Run(Vec<String>),
    /// File one owner question carrying this argv (the caller's own words, no `--json`).
    Ask(Vec<String>),
}

/// Why an argv is refused: the contract's `argv-not-allowed`, or `recipient-not-allowed` for a `--to` outside the
/// values the persona's row allows, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused(pub String);

/// Opens the reason of a refusal whose code is `recipient-not-allowed`.
const RECIPIENT_REASON: &str = "recipient-not-allowed: ";

impl Refused {
    /// The contract's refusal code for this refusal.
    pub fn code(&self) -> &'static str {
        if self.0.starts_with(RECIPIENT_REASON) {
            "recipient-not-allowed"
        } else {
            "argv-not-allowed"
        }
    }
}

/// Whether `value` is one of `allowed`: an exact match; for an allowed value ending in `*`, any value with that prefix;
/// for one starting with `*` (such as `*/plan`), any value with that suffix.
fn value_allowed(allowed: &[String], value: &str) -> bool {
    allowed.iter().any(|a| {
        if let Some(prefix) = a.strip_suffix('*') {
            value.starts_with(prefix)
        } else if let Some(suffix) = a.strip_prefix('*') {
            value.ends_with(suffix)
        } else {
            a == value
        }
    })
}

fn refuse<T>(why: impl Into<String>) -> Result<T, Refused> {
    Err(Refused(why.into()))
}

/// The argv as plain strings: a non-empty array of at most [`MAX_WORDS`] strings, none empty, over-long or holding NUL.
pub fn words_of(value: &Value) -> Result<Vec<String>, Refused> {
    let Some(list) = value.as_array() else {
        return refuse("argv must be an array of strings");
    };
    if list.is_empty() || list.len() > MAX_WORDS {
        return refuse(format!("argv must hold 1 to {MAX_WORDS} words"));
    }
    list.iter()
        .map(|word| match word.as_str() {
            Some(text)
                if !text.is_empty() && text.len() <= MAX_WORD_BYTES && !text.contains('\0') =>
            {
                Ok(text.to_owned())
            }
            _ => refuse("every argv element must be a plain non-empty string"),
        })
        .collect()
}

fn is_verb_word(word: &str) -> bool {
    let mut chars = word.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The `(code, message)` of `... provider failed: <code>: <message>`, when `<code>` is a verb word.
fn provider_refusal(text: &str) -> Option<(String, String)> {
    const MARK: &str = "provider failed: ";
    let rest = &text[text.rfind(MARK)? + MARK.len()..];
    let (code, message) = rest.split_once(": ")?;
    is_verb_word(code).then(|| (code.to_owned(), message.trim().to_owned()))
}

/// A plain project-relative path (no root, no `..`).
#[cfg(unix)]
fn plain_relative(path: &str) -> bool {
    !path.is_empty()
        && Path::new(path)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}

/// Whether the config key `edit` and the protected path `guard` (a `*` segment stands for any one key) lie on one
/// branch: one is the other or a prefix of it, so a whole-object edit (`runner`) is caught as well as a leaf
/// (`runner.executors.x`). A key that does not parse is protected: the window cannot tell what it names.
fn protected(edit: &str, guard: &str) -> bool {
    use fgos_yaml_doc::path::parse_path;
    use fgos_yaml_doc::Segment;
    let (Ok(edit), Ok(guard)) = (parse_path(edit), parse_path(guard)) else {
        return true;
    };
    edit.iter()
        .zip(guard.iter())
        .all(|(have, want)| match want {
            Segment::Key(key) if key == "*" => true,
            _ => have == want,
        })
}

/// The one shape of an allowed `config patch`: `config patch <file> [--reason <text>]`. Returns the file word.
fn patch_file_of(argv: &[String]) -> Result<&str, Refused> {
    let shape = "config patch takes exactly <file> [--reason <text>]";
    let Some(file) = argv.get(2).filter(|w| !w.starts_with('-')) else {
        return refuse(shape);
    };
    let tail_ok = match &argv[3..] {
        [] => true,
        [flag, _] => flag == "--reason",
        [one] => one.starts_with("--reason="),
        _ => false,
    };
    if tail_ok {
        Ok(file)
    } else {
        refuse(shape)
    }
}

/// `openat` of `name` under `dir`, read-only and never following a symlink; `extra` adds flags.
#[cfg(unix)]
fn open_at(
    dir: &std::fs::File,
    name: &std::ffi::OsStr,
    extra: libc::c_int,
) -> std::io::Result<std::fs::File> {
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(name.as_bytes())
        .map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
    // SAFETY: `c` is a NUL-terminated name and `dir` is an open descriptor for the whole call.
    let fd = unsafe {
        libc::openat(
            dir.as_raw_fd(),
            c.as_ptr(),
            libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC | extra,
        )
    };
    if fd < 0 {
        Err(std::io::Error::last_os_error())
    } else {
        // SAFETY: `fd` is a fresh descriptor this call owns.
        Ok(unsafe { std::fs::File::from_raw_fd(fd) })
    }
}

/// A symlink on a component (`ELOOP`, or `ENOTDIR` where a directory was required) is refused by name.
#[cfg(unix)]
fn no_follow_refusal(err: &std::io::Error, other: Refused) -> Refused {
    if matches!(err.raw_os_error(), Some(libc::ELOOP | libc::ENOTDIR)) {
        Refused("the config patch file may not go through a symlink".into())
    } else {
        other
    }
}

/// Opens `file` under `root` the way a head may name it: a plain project-relative path outside `.fgos`, no symlink on
/// any component, a regular file. Reads at most [`MAX_PATCH_BYTES`].
#[cfg(unix)]
fn read_patch_file(root: &Path, file: &str) -> Result<Vec<u8>, Refused> {
    use std::io::Read;
    if !plain_relative(file) {
        return refuse("the config patch file must be a plain project-relative path");
    }
    if Path::new(file)
        .components()
        .any(|c| c.as_os_str() == ".fgos")
    {
        return refuse("the config patch file may not live under .fgos");
    }
    let unreadable = || Refused("the config patch file cannot be read by the window".into());
    // Each component is opened relative to the one before with no-follow, so a symlink swapped in on any component
    // after a check cannot redirect the read: the kernel refuses it instead of the window racing a stat.
    let mut dir = std::fs::File::open(root).map_err(|_| unreadable())?;
    let parts: Vec<&std::ffi::OsStr> = Path::new(file)
        .components()
        .map(Component::as_os_str)
        .collect();
    let Some((last, parents)) = parts.split_last() else {
        return refuse("the config patch file must be a plain project-relative path");
    };
    for part in parents {
        dir = open_at(&dir, part, libc::O_DIRECTORY)
            .map_err(|e| no_follow_refusal(&e, unreadable()))?;
    }
    let opened =
        open_at(&dir, last, libc::O_NONBLOCK).map_err(|e| no_follow_refusal(&e, unreadable()))?;
    if !opened.metadata().map_err(|_| unreadable())?.is_file() {
        return refuse("the config patch file is not a regular file");
    }
    let mut bytes = Vec::new();
    opened
        .take(MAX_PATCH_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| unreadable())?;
    if bytes.len() as u64 > MAX_PATCH_BYTES {
        return refuse("the config patch file is over the size the window reads");
    }
    Ok(bytes)
}

/// Copies the checked patch bytes into a new private file at `stage` (owner-only, never overwriting).
#[cfg(unix)]
fn stage_patch(stage: &Path, bytes: &[u8]) -> Result<(), Refused> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let refused = || Refused("the window could not stage the config patch for the host".into());
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(stage)
        .map_err(|_| refused())?;
    // Only a file this call created is removed on failure; a path that already existed is never touched.
    file.write_all(bytes).map_err(|_| {
        let _ = std::fs::remove_file(stage);
        refused()
    })
}

/// Heads run inside a Unix sandbox with a request socket, so a `config patch` window exists only there; no other
/// platform has a head to read the file for.
#[cfg(not(unix))]
fn read_patch_file(_root: &Path, _file: &str) -> Result<Vec<u8>, Refused> {
    refuse("the config patch window is available on Unix only")
}

#[cfg(not(unix))]
fn stage_patch(_stage: &Path, _bytes: &[u8]) -> Result<(), Refused> {
    refuse("the config patch window is available on Unix only")
}

/// Reads the patch file of a `config patch` and refuses it when one edit touches a protected key. Returns the bytes
/// the window checked: the host is given a private copy of exactly these, never the caller's path, so what is checked
/// is what is applied. A file the window cannot read or understand is refused rather than passed on blind.
fn check_config_patch(argv: &[String], root: &Path) -> Result<Vec<u8>, Refused> {
    let bytes = read_patch_file(root, patch_file_of(argv)?)?;
    let list = fgos_yaml_doc::parse(&bytes, fgos_yaml_doc::Profile::StrictConfig, "patch")
        .and_then(|doc| doc.to_json())
        .map_err(|_| Refused("the config patch file does not parse".into()))?;
    let Some(items) = list.as_array() else {
        return refuse("the config patch file is not a list of edits");
    };
    for item in items {
        let key = item
            .get("set")
            .or_else(|| item.get("unset"))
            .and_then(Value::as_str);
        match key {
            Some(key)
                if permissions::protected_config_paths()
                    .iter()
                    .any(|guard| protected(key, guard)) =>
            {
                return refuse(format!(
                    "config key {key} widens a head's grant, confinement, gates or release"
                ))
            }
            Some(_) => {}
            None => return refuse("a config patch edit names no key"),
        }
    }
    Ok(bytes)
}

/// Every value the argv gives `flag`, in `--flag value` and `--flag=value` spelling (a trailing bare flag has none).
fn flag_values<'a>(words: &'a [String], flag: &'a str) -> impl Iterator<Item = &'a str> {
    words.iter().enumerate().filter_map(move |(at, w)| {
        if w == flag {
            words.get(at + 1).map(String::as_str)
        } else {
            w.strip_prefix(flag).and_then(|rest| rest.strip_prefix('='))
        }
    })
}

/// A session target: a role, handle or slot key, as `fgos session read|type` take it.
fn is_target(word: &str) -> bool {
    let mut bytes = word.bytes();
    word.len() <= 128
        && bytes.next().is_some_and(|b| b.is_ascii_alphanumeric())
        && bytes.all(|b| b.is_ascii_alphanumeric() || b":@._/-".contains(&b))
}

type Screened = (Vec<String>, permissions::Verdict, Option<Vec<u8>>);

/// The refusals no persona can lift, then the table's verdict: the argv's words and the row that decided.
fn screen(persona: &str, argv: &Value, root: &Path) -> Result<Screened, Refused> {
    let words = words_of(argv)?;
    if let Some(flag) = permissions::refused_flags().iter().find(|flag| {
        words.iter().any(|w| {
            permissions::spells(w, flag)
                || (flag.len() == 2
                    && !permissions::is_long_flag(flag)
                    && w.starts_with(flag.as_str()))
        })
    }) {
        return refuse(format!(
            "{flag} changes the project root, the cwd or the environment of the call"
        ));
    }
    if !is_verb_word(&words[0]) || NOT_VERBS.contains(&words[0].as_str()) {
        return refuse(format!(
            "{:?} is not an fgos verb; raw commands are never a row",
            words[0]
        ));
    }
    if words[0] == "mailbox"
        && words.get(1).map(String::as_str) == Some("inbox")
        && words[2..]
            .iter()
            .any(|word| !matches!(word.as_str(), "--claim" | "--json"))
    {
        return refuse(
            "mailbox inbox takes only --claim and --json; its caller is the envelope's head",
        );
    }
    // A path a head names is a path of its own cage, not the host's: the client reads it there and sends the bytes
    // as stdin, so a forwarded `backlog add` only ever reads `--input -`.
    if words[0] == "backlog" && words.get(1).map(String::as_str) == Some("add") {
        let mut inputs = words[2..].iter().enumerate().filter_map(|(at, word)| {
            if word == "--input" {
                Some(words[2..].get(at + 1).map(String::as_str))
            } else {
                word.strip_prefix("--input=").map(Some)
            }
        });
        if !inputs.all(|value| value == Some("-")) {
            return refuse(
                "backlog add forwarded for a head reads only --input - (stdin): the host never opens a path the head names",
            );
        }
    }
    let patch = if words[0] == "config" && words.get(1).map(String::as_str) == Some("patch") {
        Some(check_config_patch(&words, root)?)
    } else {
        None
    };
    let Some(verdict) = permissions::decide(persona, &words) else {
        return refuse(format!(
            "{persona:?} is not a persona of the permission table"
        ));
    };
    Ok((words, verdict, patch))
}

/// What an allowing row puts on the argv's own flags: the flags the host sets, the values a flag may take, the session
/// target and the limits. `plan` and `can_i` both decide through it, so the answer and the run cannot disagree.
fn check_row_args(words: &[String], rule: &Rule) -> Result<(), Refused> {
    if let Some(flag) = rule
        .refuse_flags
        .iter()
        .find(|flag| words.iter().any(|w| permissions::spells(w, flag)))
    {
        return refuse(format!("{flag} is the host's to set, not a head's"));
    }
    for (flag, allowed) in &rule.args {
        let mut values = flag_values(words, flag);
        if values.any(|v| !value_allowed(allowed, v)) {
            let lead = if flag == "--to" { RECIPIENT_REASON } else { "" };
            return refuse(format!("{lead}{flag} takes one of {}", allowed.join(", ")));
        }
    }
    if let Some(at) = rule.target_at {
        if !words.get(at).is_some_and(|w| is_target(w)) {
            return refuse(
                "the session target must be a role, handle or slot key (letters, digits and : @ . _ / -, 1 to 128 bytes)",
            );
        }
    }
    for (flag, most) in &rule.limits {
        let mut values = flag_values(words, flag);
        if values.any(|v| v.parse::<u64>().map_or(true, |n| n > *most)) {
            return refuse(format!("{flag} takes a whole number up to {most}"));
        }
    }
    Ok(())
}

/// What the table says about `argv` for `persona` (the answer of `fgos can-i`): `allow` or `ask` as the table has it,
/// and `deny` with the reason for a refusal no persona can lift or a denying row. It runs and files nothing.
pub fn can_i(persona: &str, argv: &Value, root: &Path) -> (Decision, String) {
    match screen(persona, argv, root) {
        Err(Refused(why)) => (Decision::Deny, why),
        Ok((words, verdict, _)) => {
            if let (Decision::Allow, Some(rule)) = (verdict.decision, &verdict.rule) {
                if let Err(Refused(why)) = check_row_args(&words, rule) {
                    return (Decision::Deny, why);
                }
            }
            let line = words.join(" ");
            let why = match (verdict.decision, &verdict.rule) {
                (Decision::Allow, Some(rule)) => {
                    format!("{line}: allowed by the row {:?}", rule.prefix.join(" "))
                }
                (Decision::Deny, Some(rule)) => match &rule.reason {
                    Some(reason) => {
                        format!("{line}: denied by the row {:?}: {reason}", rule.prefix.join(" "))
                    }
                    None => format!("{line}: denied by the row {:?}", rule.prefix.join(" ")),
                },
                (_, Some(rule)) => {
                    format!("{line}: the row {:?} asks the owner", rule.prefix.join(" "))
                }
                (Decision::Deny, None) => format!(
                    "{line}: read-not-granted: no row of {persona} holds this read verb, so nothing is asked"
                ),
                (_, None) => format!("{line}: no row matches, so the owner is asked"),
            };
            (verdict.decision, why)
        }
    }
}

/// Decides one argv from `persona` (a project at `root`): the whole window in one call.
///
/// A `config patch` runs on a private copy of the bytes the window checked, written to `patch_stage` (a path the caller
/// picks inside its own run directory, and removes after the call); the host never sees the caller's path.
pub fn plan(
    persona: &str,
    argv: &Value,
    root: &Path,
    patch_stage: &Path,
) -> Result<Planned, Refused> {
    let (mut words, verdict, patch) = screen(persona, argv, root)?;
    match verdict.decision {
        Decision::Deny if verdict.rule.is_none() => refuse(format!(
            "read-not-granted: {} is a read verb {persona} does not hold; nothing is asked",
            words.join(" ")
        )),
        Decision::Deny => refuse(format!("{} is denied to {persona}", words.join(" "))),
        Decision::Ask => Ok(Planned::Ask(words)),
        Decision::Allow => {
            let rule = verdict.rule.expect("an allow has a row");
            if rule.policy != Policy::Forward {
                return refuse(format!(
                    "{} is a policy verb: send it as its own request verb, not as an argv",
                    rule.prefix.join(" ")
                ));
            }
            check_row_args(&words, &rule)?;
            if let Some(bytes) = patch {
                stage_patch(patch_stage, &bytes)?;
                words[2] = patch_stage.to_string_lossy().into_owned();
            }
            let mut run = words;
            run.extend(rule.append.iter().cloned());
            if !run.iter().any(|w| w == "--json") {
                run.push("--json".into());
            }
            Ok(Planned::Run(run))
        }
    }
}

/// A refusal the host printed on stderr: the whole block from its last `fgos: ` line to the end (or to the
/// "invocation fault recorded" note), so the hook's `ERROR` lines that follow the first line are kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StderrRefusal {
    /// The block without the leading `fgos: `, trimmed, with its line breaks.
    pub text: String,
    /// `(code, message)` from a trailing ` [<code>]`; the message does not repeat the code.
    pub bracketed: Option<(String, String)>,
    /// `(code, message)` from a leading `<code>: `, only when there is no trailing ` [<code>]`.
    pub prefixed: Option<(String, String)>,
}

impl StderrRefusal {
    /// The refusal's code: the bracketed one, else the prefixed one.
    pub fn code(&self) -> Option<&str> {
        self.bracketed
            .as_ref()
            .or(self.prefixed.as_ref())
            .map(|(code, _)| code.as_str())
    }

    /// The refusal's message: without the code when one was named, else the whole block.
    pub fn message(&self) -> &str {
        self.bracketed
            .as_ref()
            .or(self.prefixed.as_ref())
            .map_or(self.text.as_str(), |(_, message)| message.as_str())
    }
}

/// The code of a line that ends with ` [<code>]`.
fn trailing_code(line: &str) -> Option<&str> {
    let line = line.trim_end();
    let open = line.rfind(" [")?;
    let code = line[open + 2..].strip_suffix(']')?;
    is_verb_word(code).then_some(code)
}

const FAULT_NOTE: &str = "fgos: invocation fault recorded";

/// The one reader of a host refusal printed on stderr: the last line starting with `fgos: ` (not the fault note)
/// and every line after it up to the note. `None` when the host printed no such line.
pub fn read_refusal(stderr: &str) -> Option<StderrRefusal> {
    let lines: Vec<&str> = stderr.lines().collect();
    let start = lines
        .iter()
        .rposition(|l| l.starts_with("fgos: ") && !l.starts_with(FAULT_NOTE))?;
    let end = lines[start..]
        .iter()
        .position(|l| l.starts_with(FAULT_NOTE))
        .map_or(lines.len(), |at| start + at);
    // Text printed after the bracketed line (a cleanup note) is not part of the refusal: end at the last line
    // that ends with ` [<code>]` when there is one.
    let end = lines[start..end]
        .iter()
        .rposition(|l| trailing_code(l).is_some())
        .map_or(end, |at| start + at + 1);
    let block = lines[start..end].join("\n");
    let text = block["fgos: ".len()..].trim().to_owned();
    let bracketed = text.rfind(" [").and_then(|open| {
        let code = text[open + 2..].strip_suffix(']')?;
        is_verb_word(code).then(|| {
            let head = &text[..open];
            // A several-line block that opens with the same `<code>: ` does not repeat the code in its message.
            let message = if head.contains('\n') {
                head.strip_prefix(code)
                    .and_then(|rest| rest.strip_prefix(": "))
                    .unwrap_or(head)
            } else {
                head
            };
            (code.to_owned(), message.to_owned())
        })
    });
    let prefixed = if bracketed.is_none() {
        text.split_once(": ")
            .filter(|(code, _)| is_verb_word(code))
            .map(|(code, message)| (code.to_owned(), message.to_owned()))
    } else {
        None
    };
    Some(StderrRefusal {
        text,
        bracketed,
        prefixed,
    })
}

/// The host's answer to a forwarded argv: its JSON `data` (the whole document when it has none), or its own refusal
/// as `(code, message)`. A host verb's `--json` answer is one pretty-printed document; a route prints one line.
pub fn read_answer(
    success: bool,
    stdout: &str,
    stderr: &str,
    exit: Option<i32>,
) -> Result<Value, (String, String)> {
    let whole = stdout.trim();
    // `inbox --claim --json` streams its frames before finishing the claim, then prints the JSON receipt. Keep
    // that ordering: read the trailing document rather than buffering or finishing mail before its output write.
    let trailing = whole.match_indices('\n').rev().find_map(|(at, _)| {
        let suffix = whole[at + 1..].trim();
        suffix
            .starts_with('{')
            .then(|| serde_json::from_str::<Value>(suffix).ok())
            .flatten()
            .filter(Value::is_object)
            .map(|doc| (doc, &whole[..at + 1]))
    });
    let prefix = trailing.as_ref().map_or("", |(_, prefix)| *prefix);
    let document = serde_json::from_str::<Value>(whole)
        .ok()
        .filter(Value::is_object)
        .or_else(|| trailing.map(|(doc, _)| doc))
        .or_else(|| {
            whole.lines().rev().find_map(|line| {
                serde_json::from_str::<Value>(line.trim())
                    .ok()
                    .filter(Value::is_object)
            })
        });
    if success {
        return match document {
            None => Err((
                "host-output-unreadable".into(),
                "the host verb printed no JSON document".into(),
            )),
            Some(doc) => {
                let mut data = doc.get("data").cloned().unwrap_or(doc);
                if !prefix.is_empty() && data["claimed"].is_array() && data.is_object() {
                    data["text"] = Value::String(prefix.trim_end().to_owned());
                }
                let size = data.to_string().len();
                if size > ANSWER_MAX_BYTES {
                    Err(("reply-too-large".into(), format!("the host verb answered {size} bytes, over the {ANSWER_MAX_BYTES} one reply carries")))
                } else {
                    Ok(data)
                }
            }
        };
    }
    let refusal = read_refusal(stderr);
    let printed = refusal.as_ref().map(|r| r.text.clone());
    let bracketed = refusal.and_then(|r| r.bracketed);
    let data = document.as_ref().map(|doc| doc.get("data").unwrap_or(doc));
    // A verb that refused several things at once (`workflow propose`) lists them in `refusals[]`: the first
    // entry names the code, and every entry reads as `<code> (<slice>): <detail>`.
    let listed: Vec<&Value> = data
        .into_iter()
        .chain(document.as_ref())
        .find_map(|d| d["refusals"].as_array())
        .map(|list| list.iter().collect())
        .unwrap_or_default();
    let listed_code = listed
        .first()
        .and_then(|r| r["code"].as_str())
        .filter(|c| is_verb_word(c))
        .map(String::from);
    let listed_message = listed_code.as_ref().map(|_| {
        listed
            .iter()
            .map(|r| {
                let code = r["code"].as_str().unwrap_or_default();
                let slice = r["slice"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .map_or(String::new(), |s| format!(" ({s})"));
                format!(
                    "{code}{slice}: {}",
                    r["detail"].as_str().unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    });
    let doc_code = listed_code.or_else(|| {
        document
            .as_ref()
            .into_iter()
            .chain(data)
            .find_map(|d| d["code"].as_str().or_else(|| d["error"]["code"].as_str()))
            .filter(|c| is_verb_word(c))
            .map(String::from)
    });
    let doc_message = listed_message.or_else(|| {
        document
            .as_ref()
            .into_iter()
            .chain(data)
            .find_map(|d| {
                d["message"]
                    .as_str()
                    .or_else(|| d["error"]["message"].as_str())
                    .or_else(|| d["text"].as_str())
            })
            .map(String::from)
    });
    // Legacy mailbox answers print the frame contract, without a code field. Recognize only its fixed leading
    // refusal forms, never a code-shaped word in arbitrary peer content or explanatory text.
    let domain = |text: &str| {
        let code = text
            .strip_prefix("Refused: ")
            .and_then(|rest| rest.split(['.', ' ', '\n']).next())
            .or_else(|| {
                text.strip_prefix("Not done: the mailbox record failed (")
                    .and_then(|rest| rest.split_once(')').map(|(code, _)| code))
            })
            .or_else(|| {
                text.strip_prefix("Not done: there is no mailbox record here (")
                    .and_then(|rest| rest.split_once(')').map(|(code, _)| code))
            });
        code.filter(|code| is_verb_word(code))
            .map(|code| (code.to_owned(), text.to_owned()))
    };
    let provider = if doc_code.is_none() && bracketed.is_none() {
        doc_message
            .as_deref()
            .into_iter()
            .chain(printed.as_deref())
            .chain(document.is_none().then_some(whole))
            .find_map(|text| {
                provider_refusal(text).or_else(|| domain(text)).or_else(|| {
                    printed.as_deref().filter(|p| *p == text).and_then(|p| {
                        let p = p.strip_prefix("error: ").unwrap_or(p);
                        let (code, message) = p.split_once(": ")?;
                        (is_verb_word(code) && !matches!(code, "error" | "warning" | "mailbox"))
                            .then(|| (code.to_owned(), message.to_owned()))
                    })
                })
            })
    } else {
        None
    };
    let code = doc_code
        .or_else(|| bracketed.as_ref().map(|(c, _)| c.clone()))
        .or_else(|| provider.as_ref().map(|(c, _)| c.clone()))
        .unwrap_or_else(|| {
            // A host verb that answered `ok: false` with its own text (a mail the host refused, for one) has a
            // reason to show: name it a host refusal, never the silent-death code.
            let refused_with_text =
                data.is_some_and(|d| d["ok"] == Value::Bool(false) && d["text"].as_str().is_some());
            if refused_with_text {
                "host-refused".into()
            } else if whole.is_empty() && stderr.trim().is_empty() {
                "host-failed".into()
            } else {
                "host-output-unreadable".into()
            }
        });
    let message = provider
        .map(|(_, m)| m)
        .or(doc_message)
        .or_else(|| bracketed.map(|(_, m)| m))
        .or(printed)
        .unwrap_or_else(|| {
            let ended = exit.map_or("terminated by a signal".into(), |c| format!("exit {c}"));
            if whole.is_empty() && stderr.trim().is_empty() {
                format!("the host verb died with no output ({ended})")
            } else {
                format!(
                    "the host verb ended with unrecognized output ({ended}): {}",
                    if whole.is_empty() {
                        stderr.trim()
                    } else {
                        whole
                    }
                )
            }
        });
    Err((code, message))
}

#[cfg(test)]
mod value_matcher_tests {
    use super::value_allowed;

    fn allowed(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| (*v).to_owned()).collect()
    }

    #[test]
    fn a_leading_star_value_matches_by_suffix_and_the_other_forms_are_unchanged() {
        let plan = allowed(&["main", "*/plan"]);
        assert!(value_allowed(&plan, "main"));
        assert!(value_allowed(&plan, "261220-0011-head-grants/plan"));
        for refused in ["feature", "HEAD~1", "plan", "a/plan/x", "main2", ""] {
            assert!(!value_allowed(&plan, refused), "{refused}");
        }
        let prefixed = allowed(&["head:secretary-*"]);
        assert!(value_allowed(&prefixed, "head:secretary-miu"));
        assert!(!value_allowed(&prefixed, "head:lead-x"));
    }
}
