//! The main-checkout delete guard: judges whether a shell command an agent is about to run would mass-delete
//! inside the main checkout of a fgOS project. The PreToolUse hook `fgos hook main-checkout-delete-guard` asks it
//! before every shell tool call.
//!
//! The main checkout holds what git cannot restore: `.fgos` (installation, runtime, assignments, locks), `.claude`,
//! `target`, `node_modules`. One `xargs rm -rf` after a failed `cd` deletes all of it. The guard errs toward
//! refusing: false positives cost a rephrased command, a missed wipe costs a day. It is a net for the common
//! accidents, not a sandbox, and it does not judge:
//!   - code run by an interpreter (`python -c`, `node -e`, `perl -e`, `ruby -e`) or by a script file;
//!   - `rsync --delete`, `mv` with a glob that sweeps a runtime directory, `shred`, `truncate`, or a `>` redirect
//!     over a file;
//!   - a deletion by git itself (`git rm -r`, `git checkout -- .`; `main-checkout-reset` has its own guard);
//!   - any command it cannot read as text (an alias, a function defined earlier, `eval` of a variable).
//!
//! Refused forms, each judged in every directory the command may run in:
//!   - `git clean` with -x or -X inside a main checkout (`git -C` names the directory);
//!   - `xargs ... rm` inside a main checkout;
//!   - `rm -r` whose target is a main checkout root, an ancestor of one, or one of its top-level runtime
//!     directories (globs judged by their static directory);
//!   - `find ... -delete` or `-exec rm` whose start path lies in a main checkout or above one.
//!
//! The inner command of `xargs` and `find -exec` is unwrapped (sudo and the like), and a shell's script is judged
//! too: its -c operand or a heredoc fed to it. Scope is mass deletes only: `rm -r` of a deeper path such as
//! `.fgos/installation` is a named delete and stays allowed. A command whose directory or operand cannot be resolved
//! (a variable, a command substitution, `cd -`) is refused when it may run in a main checkout.
//!
//! The checkout layout is read from the filesystem, never from a git process: a main checkout has a `.git`
//! directory and a `.fgos` directory; a linked worktree has a `.git` file, and its main checkout is the one
//! [`crate::main_checkout_root`] trusts. The directories judged here often do not exist (a `cd` into a worktree
//! that failed to be created).
//!
//! Word-splitting traps: a CLI whose shell fgOS cannot pin (codex) runs the account's own shell, which may be zsh.
//! There an unquoted `$VAR` as a `for ... in` list stays one word, and an unquoted glob that matches nothing aborts
//! the command. The caller names the CLI; the guard reads that CLI's shell (default: the account's login shell) and
//! judges these two forms only when it is zsh.
//!
//! Directory tracking: `cd T` joined by `&&` narrows the directory to T; a pipeline binds tighter, so `|` keeps it.
//! Any `;`, newline, `||` or `&` puts the directory the and-list started in back into play, because after a failed
//! `cd` the shell keeps going there. `NAME=literal` and `export NAME=literal` are followed. A subshell or command
//! substitution keeps its `cd` to itself.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Component, Path, PathBuf};

const RUNTIME_DIRS: [&str; 4] = [".fgos", ".claude", "target", "node_modules"];
const OPERATORS: [&str; 10] = ["&&", "||", ";;", "|&", ";", "|", "&", "(", ")", "\n"];
const KEYWORDS: [&str; 14] = [
    "{", "}", "!", "if", "then", "else", "elif", "fi", "do", "done", "while", "until", "esac",
    "time",
];
const WRAPPERS: [&str; 11] = [
    "sudo", "command", "builtin", "exec", "nohup", "nice", "env", "timeout", "stdbuf", "ionice",
    "doas",
];
const SHELLS: [&str; 5] = ["sh", "bash", "zsh", "dash", "ksh"];
const XARGS_ARG_OPTIONS: [&str; 11] = [
    "-I", "-L", "-n", "-P", "-d", "-s", "-a", "-E", "-e", "-i", "-l",
];
/// CLIs fgOS cannot pin to bash. omp is absent on purpose: its plain tool runs an embedded bash-compatible engine.
/// agy is absent on live evidence (2026-12-05, agy 1.5.25 under a zsh login shell ran its tool under bash 5.3.9).
/// Codex runs the account's login shell, so it stays.
const CANNOT_PIN_CLIS: [&str; 1] = ["codex"];
const MAX_DEPTH: usize = 8;
/// The judged script's `$HOME`: `~` and a bare `cd` go there.
const SHELL_HOME: &str = "HOME";

/// One call of the guard.
#[derive(Debug, Clone, Default)]
pub struct DeleteGuardCall<'a> {
    /// The shell script the tool is about to run.
    pub command: &'a str,
    /// The directory it runs in; `None` when unknown.
    pub cwd: Option<&'a Path>,
    /// `HOME`, for `~` and a bare `cd`.
    pub home: Option<&'a str>,
    /// `CLAUDE_PROJECT_DIR`: a second directory whose main checkout is known to the guard.
    pub project_dir: Option<&'a str>,
    /// The calling agent CLI, as its hook row names it (`codex`).
    pub cli: Option<&'a str>,
    /// The CLI's shell; `None` reads the account's login shell.
    pub shell: Option<&'a str>,
}

/// The guard's verdict: blocked when any reason was found; each reason names the form and the main checkout.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeleteGuardVerdict {
    pub blocked: bool,
    pub reasons: Vec<String>,
}

/// Judges `call.command` as a shell would run it from `call.cwd`.
pub fn judge_delete_command(call: &DeleteGuardCall<'_>) -> DeleteGuardVerdict {
    let mut ctx = Ctx {
        reasons: Vec::new(),
        known_roots: Vec::new(),
        traps_on: false,
        arrays: HashSet::new(),
        plain_scalars: HashSet::new(),
        home: call.home.filter(|h| !h.is_empty()).map(str::to_owned),
    };
    let cwd = call.cwd.filter(|c| !c.as_os_str().is_empty()).map(absolute);
    if let Some(dir) = &cwd {
        ctx.note_roots(&Some(dir.clone()));
    }
    if let Some(dir) = call.project_dir.filter(|d| !d.is_empty()) {
        ctx.note_roots(&Some(absolute(Path::new(dir))));
    }
    let shell = call.shell.map(str::to_owned).unwrap_or_else(login_shell);
    ctx.traps_on =
        call.cli.is_some_and(|cli| CANNOT_PIN_CLIS.contains(&cli)) && basename(&shell) == "zsh";
    let mut vars = Vars::new();
    vars.insert(SHELL_HOME.to_owned(), ctx.home.clone());
    analyze(call.command, vec![cwd], vars, &mut ctx, 0);
    let mut seen = HashSet::new();
    let reasons: Vec<String> = ctx
        .reasons
        .into_iter()
        .filter(|r| seen.insert(r.clone()))
        .collect();
    DeleteGuardVerdict {
        blocked: !reasons.is_empty(),
        reasons,
    }
}

/// The refusal shown to the agent: what was refused, why, and the doors that are safe. A refusal of shell
/// word-splitting traps only prints the trap lines and their fix hints.
pub fn delete_guard_refusal(reasons: &[String]) -> String {
    let head = format!(
        "BLOCKED by the fgOS main-checkout delete guard: {}.",
        reasons.join("; ")
    );
    if !reasons.is_empty()
        && reasons
            .iter()
            .all(|r| r.starts_with("word-splitting trap:"))
    {
        return head;
    }
    [
        head.as_str(),
        "The main checkout holds what git cannot restore (.fgos, .claude, target, node_modules); one mass delete there, for example after a cd that failed, wipes it.",
        "Safe doors: remove a linked worktree with `fgos worktree remove <path> --delivered-to <ref> --discard-ignored`; clean one by naming it, `git -C <linked-worktree> clean ...`, after checking it exists; delete single named files with a plain `rm <file>`.",
        "If a mass delete in the main checkout is really intended, ask the owner to run it in their own terminal.",
    ]
    .join("\n")
}

/// The account's login shell (where codex takes its shell from, never `$SHELL`); empty when unknown.
fn login_shell() -> String {
    #[cfg(unix)]
    {
        // SAFETY: getpwuid returns a pointer into static storage or null; the string is copied at once.
        unsafe {
            let entry = libc::getpwuid(libc::getuid());
            if !entry.is_null() && !(*entry).pw_shell.is_null() {
                return std::ffi::CStr::from_ptr((*entry).pw_shell)
                    .to_string_lossy()
                    .into_owned();
            }
        }
    }
    String::new()
}

// ---------------------------------------------------------------------------------------------------------------
// Lexer: POSIX shell words and control operators, enough to find the commands
// ---------------------------------------------------------------------------------------------------------------

/// Shell variables known so far: `Some(value)` a literal, `None` a value that could not be read.
type Vars = HashMap<String, Option<String>>;

#[derive(Debug, Clone, Default)]
struct Word {
    text: String,
    /// Some part could not be resolved (a variable, a substitution).
    dynamic: bool,
    /// An unquoted glob or brace character.
    glob: bool,
    /// An unquoted `*`.
    wild: bool,
    /// The variable an unquoted expansion in the word named.
    scalar: Option<String>,
    quoted: bool,
    /// The scripts of the word's command substitutions.
    subs: Vec<String>,
}

#[derive(Debug, Clone)]
enum Item {
    Word(Word),
    Op(&'static str),
    /// A heredoc or here-string body: a shell reading it runs it as its script.
    Heredoc {
        text: String,
        dynamic: bool,
    },
}

struct Lexer {
    src: Vec<char>,
    i: usize,
    items: VecDeque<Item>,
    word: Option<Word>,
    /// Where the next heredoc body starts (the line after the one being read), or `None` when none is pending.
    body_at: Option<usize>,
    finished: bool,
}

fn find_char(src: &[char], c: char, from: usize) -> Option<usize> {
    src.get(from..)?
        .iter()
        .position(|&x| x == c)
        .map(|p| p + from)
}

fn slice(src: &[char], from: usize, to: usize) -> String {
    let to = to.min(src.len());
    if from >= to {
        return String::new();
    }
    src[from..to].iter().collect()
}

fn starts_with_at(src: &[char], i: usize, pat: &str) -> bool {
    let mut k = i;
    for p in pat.chars() {
        if src.get(k) != Some(&p) {
            return false;
        }
        k += 1;
    }
    true
}

fn is_name_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_name(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(is_name_start) && chars.all(is_name_char)
}

/// Reads `$(...)` or `` `...` `` starting at `i` (just past the opener); returns the inner text and the index after
/// the closer. Quotes are skipped so a `)` inside them does not close.
fn read_substitution(src: &[char], mut i: usize, closer: char) -> (String, usize) {
    let mut depth = 1;
    let start = i;
    while i < src.len() {
        let c = src[i];
        if c == '\\' {
            i += 2;
            continue;
        }
        if closer == ')' && c == '\'' {
            match find_char(src, '\'', i + 1) {
                Some(close) => {
                    i = close + 1;
                    continue;
                }
                None => break,
            }
        }
        if closer == ')' && c == '"' {
            i += 1;
            while i < src.len() && src[i] != '"' {
                i += if src[i] == '\\' { 2 } else { 1 };
            }
            i += 1;
            continue;
        }
        if closer == ')' && c == '(' {
            depth += 1;
        }
        if c == closer {
            depth -= 1;
            if depth == 0 {
                return (slice(src, start, i), i + 1);
            }
        }
        i += 1;
    }
    (slice(src, start, src.len()), src.len())
}

/// The raw text of one shell word starting at `i` (quotes kept), for redirection targets.
fn read_raw_word(src: &[char], i: usize) -> String {
    let mut j = i;
    while j < src.len() && !(src[j].is_whitespace() || ";&|()<>".contains(src[j])) {
        if src[j] == '\'' {
            j = find_char(src, '\'', j + 1).map_or(src.len(), |c| c + 1);
            continue;
        }
        if src[j] == '"' {
            j += 1;
            while j < src.len() && src[j] != '"' {
                j += if src[j] == '\\' { 2 } else { 1 };
            }
            j += 1;
            continue;
        }
        if src[j] == '\\' {
            j += 2;
            continue;
        }
        j += 1;
    }
    slice(src, i, j)
}

impl Lexer {
    fn new(src: &str) -> Self {
        Self {
            src: src.chars().collect(),
            i: 0,
            items: VecDeque::new(),
            word: None,
            body_at: None,
            finished: false,
        }
    }

    /// The next word, operator or heredoc. Everything complete is handed out before reading on, so an assignment the
    /// caller runs in between is visible (through `vars`) to the words after it.
    fn next(&mut self, vars: &Vars) -> Option<Item> {
        loop {
            if let Some(item) = self.items.pop_front() {
                return Some(item);
            }
            if self.i >= self.src.len() {
                if self.finished {
                    return None;
                }
                self.finished = true;
                self.end_word();
                continue;
            }
            self.step(vars);
        }
    }

    fn start_word(&mut self) -> &mut Word {
        self.word.get_or_insert_with(Word::default)
    }

    fn end_word(&mut self) {
        if let Some(word) = self.word.take() {
            self.items.push_back(Item::Word(word));
        }
    }

    fn expand_var(&mut self, name: &str, vars: &Vars) {
        let word = self.start_word();
        if !word.quoted {
            word.scalar = Some(name.to_owned());
        }
        match vars.get(name) {
            Some(Some(value)) => word.text.push_str(value),
            _ => word.dynamic = true,
        }
    }

    fn read_dollar(&mut self, i: usize, vars: &Vars) -> usize {
        let src = &self.src;
        let next = src.get(i + 1).copied();
        if next == Some('(') {
            if src.get(i + 2) == Some(&'(') {
                let (_, end) = read_substitution(src, i + 3, ')');
                let (_, end) = read_substitution(src, end, ')');
                self.start_word().dynamic = true;
                return end;
            }
            let (inner, end) = read_substitution(src, i + 2, ')');
            let word = self.start_word();
            word.dynamic = true;
            word.subs.push(inner);
            return end;
        }
        if next == Some('{') {
            let close = find_char(src, '}', i + 2);
            let body = slice(src, i + 2, close.unwrap_or(src.len()));
            let end = close.map_or(src.len(), |c| c + 1);
            if is_name(&body) {
                self.expand_var(&body, vars);
            } else {
                self.start_word().dynamic = true;
            }
            return end;
        }
        if next.is_some_and(is_name_start) {
            let mut j = i + 1;
            while j < src.len() && is_name_char(src[j]) {
                j += 1;
            }
            let name = slice(src, i + 1, j);
            self.expand_var(&name, vars);
            return j;
        }
        if next.is_some_and(|c| c.is_ascii_digit() || "@*#?$!-".contains(c)) {
            self.start_word().dynamic = true;
            return i + 2;
        }
        self.start_word().text.push('$');
        i + 1
    }

    fn step(&mut self, vars: &Vars) {
        let i = self.i;
        let c = self.src[i];
        let next = self.src.get(i + 1).copied();
        if c == '\\' {
            if next == Some('\n') {
                self.i += 2;
                return;
            }
            let word = self.start_word();
            if let Some(n) = next {
                word.text.push(n);
            }
            self.i += 2;
            return;
        }
        if c == '\'' {
            let close = find_char(&self.src, '\'', i + 1);
            let text = slice(&self.src, i + 1, close.unwrap_or(self.src.len()));
            let word = self.start_word();
            word.quoted = true;
            word.text.push_str(&text);
            self.i = close.map_or(self.src.len(), |c| c + 1);
            return;
        }
        if c == '"' {
            self.start_word().quoted = true;
            let mut j = i + 1;
            while j < self.src.len() && self.src[j] != '"' {
                let ch = self.src[j];
                let after = self.src.get(j + 1).copied();
                if ch == '\\' && after.is_some_and(|a| "$`\"\\\n".contains(a)) {
                    if after != Some('\n') {
                        self.start_word().text.push(after.unwrap_or_default());
                    }
                    j += 2;
                    continue;
                }
                if ch == '$' {
                    j = self.read_dollar(j, vars);
                    continue;
                }
                if ch == '`' {
                    let (inner, end) = read_substitution(&self.src, j + 1, '`');
                    let word = self.start_word();
                    word.dynamic = true;
                    word.subs.push(inner);
                    j = end;
                    continue;
                }
                self.start_word().text.push(ch);
                j += 1;
            }
            self.i = j + 1;
            return;
        }
        if c == '$' {
            self.i = self.read_dollar(i, vars);
            return;
        }
        if c == '`' {
            let (inner, end) = read_substitution(&self.src, i + 1, '`');
            let word = self.start_word();
            word.dynamic = true;
            word.subs.push(inner);
            self.i = end;
            return;
        }
        if c == ' ' || c == '\t' {
            self.end_word();
            self.i += 1;
            return;
        }
        if c == '#' && self.word.is_none() {
            let mut j = i;
            while j < self.src.len() && self.src[j] != '\n' {
                j += 1;
            }
            self.i = j;
            return;
        }
        if c == '>' || c == '<' || (c == '&' && next == Some('>')) {
            self.redirection(i);
            return;
        }
        if let Some(op) = OPERATORS.iter().find(|op| starts_with_at(&self.src, i, op)) {
            self.end_word();
            let mapped: &'static str = match *op {
                ";;" => ";",
                "|&" => "|",
                other => other,
            };
            self.items.push_back(Item::Op(mapped));
            self.i = i + op.chars().count();
            // The heredoc bodies of this line were read with their commands; the shell goes on after them.
            if *op == "\n" {
                if let Some(at) = self.body_at.take() {
                    self.i = at;
                }
            }
            return;
        }
        let home = match vars.get(SHELL_HOME) {
            Some(Some(h)) if !h.is_empty() => Some(h.clone()),
            _ => None,
        };
        let word = self.start_word();
        if "*?[{".contains(c) {
            word.glob = true;
        }
        if c == '*' {
            word.wild = true;
        }
        let tilde_word = c == '~'
            && word.text.is_empty()
            && next.is_none_or(|n| n == '/' || n.is_whitespace() || ";&|)".contains(n));
        if tilde_word {
            match home {
                Some(h) => word.text.push_str(&h),
                None => word.dynamic = true,
            }
        } else {
            word.text.push(c);
        }
        self.i += 1;
    }

    /// A redirection: an fd number before it is not a word; its target word is dropped. A heredoc or here-string
    /// becomes an item of the command it feeds.
    fn redirection(&mut self, i: usize) {
        let fd_number = self.word.as_ref().is_some_and(|word| {
            !word.quoted
                && !word.dynamic
                && !word.text.is_empty()
                && word.text.chars().all(|c| c.is_ascii_digit())
        });
        if fd_number {
            self.word = None;
        }
        self.end_word();
        const REDIRECTS: [&str; 13] = [
            "<<-", "<<<", "<<", ">>", ">&", "<&", ">|", "<>", "&>>", "&>", ">", "<", "",
        ];
        let op = REDIRECTS
            .iter()
            .find(|op| starts_with_at(&self.src, i, op))
            .copied()
            .unwrap_or("");
        let mut j = i + op.chars().count();
        while j < self.src.len() && (self.src[j] == ' ' || self.src[j] == '\t') {
            j += 1;
        }
        let raw = read_raw_word(&self.src, j);
        let target = first_word(&raw);
        j += raw.chars().count();
        self.i = j;
        if op == "<<<" {
            let (text, dynamic) = target
                .as_ref()
                .map_or((String::new(), false), |w| (w.text.clone(), w.dynamic));
            self.items.push_back(Item::Heredoc { text, dynamic });
        }
        if op == "<<" || op == "<<-" {
            if self.body_at.is_none() {
                self.body_at =
                    Some(find_char(&self.src, '\n', j).map_or(self.src.len(), |e| e + 1));
            }
            let delimiter = target.map(|w| w.text).unwrap_or_default();
            let mut lines = Vec::new();
            let mut at = self.body_at.unwrap_or(self.src.len());
            while at < self.src.len() {
                let eol = find_char(&self.src, '\n', at);
                let line = slice(&self.src, at, eol.unwrap_or(self.src.len()));
                at = eol.map_or(self.src.len(), |e| e + 1);
                let judged = if op == "<<-" {
                    line.trim_start_matches('\t')
                } else {
                    line.as_str()
                };
                if judged == delimiter {
                    break;
                }
                lines.push(line);
            }
            self.body_at = Some(at);
            self.items.push_back(Item::Heredoc {
                text: lines.join("\n"),
                dynamic: false,
            });
        }
    }
}

/// The first word of `src`, read with no variables known.
fn first_word(src: &str) -> Option<Word> {
    let vars = Vars::new();
    let mut lexer = Lexer::new(src);
    while let Some(item) = lexer.next(&vars) {
        if let Item::Word(word) = item {
            return Some(word);
        }
    }
    None
}

// ---------------------------------------------------------------------------------------------------------------
// Checkout layout and paths
// ---------------------------------------------------------------------------------------------------------------

/// `p` made absolute and normalized lexically (`.` and `..` folded), as a shell's `cd` would name it.
fn absolute(p: &Path) -> PathBuf {
    let joined = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("/"))
            .join(p)
    };
    normalize(&joined)
}

fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in p.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn resolve(dir: &Path, text: &str) -> PathBuf {
    normalize(&dir.join(text))
}

/// The path with its longest existing prefix canonicalized, so a symlink into a checkout is seen.
fn canonical(p: &Path) -> PathBuf {
    let start = absolute(p);
    let mut rest: Vec<std::ffi::OsString> = Vec::new();
    let mut at = start.clone();
    loop {
        if let Ok(real) = fs::canonicalize(&at) {
            let mut out = real;
            for part in rest.iter().rev() {
                out.push(part);
            }
            return out;
        }
        match (at.parent(), at.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name.to_owned());
                at = parent.to_path_buf();
            }
            _ => return start,
        }
    }
}

fn is_dir(p: &Path) -> bool {
    fs::metadata(p).is_ok_and(|m| m.is_dir())
}

fn is_main_checkout_root(dir: &Path) -> bool {
    is_dir(&dir.join(".git")) && is_dir(&dir.join(".fgos"))
}

/// The checkout `dir` lies in: the nearest directory holding a `.git` entry. A main checkout of a fgOS project
/// answers itself as main; a linked worktree answers the main checkout Git trusts for it (when that is a fgOS main
/// checkout); a `.git` directory that is not a fgOS main checkout, or no checkout, answers `None`.
struct Checkout {
    root: PathBuf,
    main: bool,
    main_root: Option<PathBuf>,
}

fn checkout_of(dir: &Path) -> Option<Checkout> {
    let mut at = canonical(dir);
    loop {
        let git = at.join(".git");
        match fs::metadata(&git) {
            Ok(meta) if meta.is_dir() => {
                return is_main_checkout_root(&at).then(|| Checkout {
                    root: at.clone(),
                    main: true,
                    main_root: Some(at.clone()),
                });
            }
            Ok(meta) if meta.is_file() => {
                let main_root = crate::main_checkout_root(&at)
                    .ok()
                    .flatten()
                    .filter(|root| root != &at && is_main_checkout_root(root));
                return Some(Checkout {
                    root: at,
                    main: false,
                    main_root,
                });
            }
            _ => {}
        }
        if !at.pop() {
            return None;
        }
    }
}

fn main_checkout_containing(dir: &Path) -> Option<PathBuf> {
    checkout_of(dir).filter(|c| c.main).map(|c| c.root)
}

fn basename(text: &str) -> &str {
    let trimmed = text.trim_end_matches('/');
    trimmed.rsplit('/').next().unwrap_or("")
}

/// The static directory of a glob or brace word: the part before the first component holding one.
fn static_part(text: &str) -> String {
    let parts: Vec<&str> = text.split('/').collect();
    match parts.iter().position(|p| p.contains(['*', '?', '[', '{'])) {
        None => text.to_owned(),
        Some(at) => {
            let joined = parts[..at].join("/");
            if !joined.is_empty() {
                joined
            } else if text.starts_with('/') {
                "/".to_owned()
            } else {
                ".".to_owned()
            }
        }
    }
}

/// Whether a `*`/`?` pattern matches `name`.
fn wildcard_match(pattern: &[char], name: &[char]) -> bool {
    let (mut p, mut n) = (0, 0);
    let (mut star, mut mark) = (None, 0);
    while n < name.len() {
        if p < pattern.len() && (pattern[p] == '?' || pattern[p] == name[n]) {
            p += 1;
            n += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star = Some(p);
            mark = n;
            p += 1;
        } else if let Some(s) = star {
            p = s + 1;
            mark += 1;
            n = mark;
        } else {
            return false;
        }
    }
    while p < pattern.len() && pattern[p] == '*' {
        p += 1;
    }
    p == pattern.len()
}

/// Whether a glob of `*` and `?` matches nothing, expanded segment by segment from `dir` (zsh aborts then). Only a
/// proven miss counts: a glob it cannot decide (no known directory, brackets, braces, `**`, an unreadable directory)
/// passes.
fn glob_matches_nothing(text: &str, dir: Option<&Path>, home: Option<&str>) -> bool {
    if text.contains(['[', '{', '\\']) || text.contains("**") {
        return false;
    }
    let (starts, rest): (Vec<PathBuf>, &str) = if let Some(rest) = text.strip_prefix("~/") {
        match home {
            Some(h) => (vec![PathBuf::from(h)], rest),
            None => return false,
        }
    } else if text.starts_with('~') {
        return false;
    } else if text.starts_with('/') {
        (vec![PathBuf::from("/")], text)
    } else {
        match dir {
            Some(d) => (vec![d.to_path_buf()], text),
            None => return false,
        }
    };
    let segments: Vec<&str> = rest.split('/').filter(|s| !s.is_empty()).collect();
    let must_be_dir = text.ends_with('/');
    let mut current = starts;
    for (k, seg) in segments.iter().enumerate() {
        let need_dir = k < segments.len() - 1 || must_be_dir;
        let mut next = Vec::new();
        for base in &current {
            if !seg.contains(['*', '?']) {
                let full = base.join(seg);
                if let Ok(meta) = fs::metadata(&full) {
                    if !need_dir || meta.is_dir() {
                        next.push(full);
                    }
                }
                continue;
            }
            let pattern: Vec<char> = seg.chars().collect();
            let entries = match fs::read_dir(base) {
                Ok(entries) => entries,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound || is_not_a_directory(&e) => {
                    continue
                }
                Err(_) => return false,
            };
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let chars: Vec<char> = name.chars().collect();
                if !wildcard_match(&pattern, &chars)
                    || (name.starts_with('.') && !seg.starts_with('.'))
                {
                    continue;
                }
                let full = base.join(&name);
                if !need_dir || is_dir(&full) {
                    next.push(full);
                }
            }
        }
        current = next;
        if current.is_empty() {
            return true;
        }
    }
    current.is_empty()
}

fn is_not_a_directory(e: &std::io::Error) -> bool {
    #[cfg(unix)]
    {
        e.raw_os_error() == Some(libc::ENOTDIR)
    }
    #[cfg(not(unix))]
    {
        let _ = e;
        false
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Judge
// ---------------------------------------------------------------------------------------------------------------

/// A directory a command may run in; `None` when it cannot be known.
type Dir = Option<PathBuf>;

struct Ctx {
    reasons: Vec<String>,
    /// Main checkouts the call is known to work in or beside: deleting an ancestor of one is refused.
    known_roots: Vec<PathBuf>,
    traps_on: bool,
    arrays: HashSet<String>,
    plain_scalars: HashSet<String>,
    home: Option<String>,
}

impl Ctx {
    fn note_roots(&mut self, dir: &Dir) {
        let Some(dir) = dir else { return };
        if let Some(root) = checkout_of(dir).and_then(|c| c.main_root) {
            if !self.known_roots.contains(&root) {
                self.known_roots.push(root);
            }
        }
    }

    fn root_below(&self, target: &Path) -> Option<PathBuf> {
        self.known_roots
            .iter()
            .find(|r| r.starts_with(target))
            .cloned()
    }
}

fn is_assignment(text: &str) -> bool {
    text.split_once('=').is_some_and(|(name, _)| is_name(name))
}

/// A non-empty value with no whitespace, glob, brace, tilde or backslash character.
fn is_plain_literal(value: &str) -> bool {
    !value.is_empty()
        && !value
            .chars()
            .any(|c| c.is_whitespace() || "*?[]{}~\\".contains(c))
}

fn word_base(w: &Word) -> &str {
    basename(&w.text)
}

/// The words of a simple command after assignments, keywords and wrapper programs (with their options) are
/// stripped.
fn command_words(words: &[Word]) -> &[Word] {
    let mut i = 0;
    loop {
        while i < words.len()
            && !words[i].quoted
            && (KEYWORDS.contains(&words[i].text.as_str()) || is_assignment(&words[i].text))
        {
            i += 1;
        }
        if i < words.len() && WRAPPERS.contains(&word_base(&words[i])) {
            let wrapper = word_base(&words[i]).to_owned();
            i += 1;
            while i < words.len()
                && (words[i].text.starts_with('-')
                    || (wrapper == "env" && is_assignment(&words[i].text)))
            {
                let text = words[i].text.as_str();
                let takes_value = wrapper == "sudo"
                    && text.len() == 2
                    && text.starts_with('-')
                    && "ugCDhprT".contains(&text[1..]);
                if takes_value || (wrapper == "nice" && text == "-n") {
                    i += 1;
                }
                i += 1;
            }
            if wrapper == "timeout" && i < words.len() && is_duration(&words[i].text) {
                i += 1;
            }
            continue;
        }
        return &words[i..];
    }
}

fn is_duration(text: &str) -> bool {
    let number = text.strip_suffix(['s', 'm', 'h', 'd']).unwrap_or(text);
    !number.is_empty() && number.chars().all(|c| c.is_ascii_digit() || c == '.')
}

/// The directory the command runs in, when the and-list pins exactly one (`cd T &&` narrows it).
fn known_dir(dirs: &[Dir]) -> Option<&Path> {
    match dirs {
        [Some(dir)] => Some(dir.as_path()),
        _ => None,
    }
}

const FOR_IN_HINT: &str = "an unquoted $VAR as a for-in list is one word in zsh; use an array (quoted \"${arr[@]}\") or while read";
const GLOB_HINT: &str = "an unquoted glob that matches nothing aborts the command in zsh; quote it ('--include=*.rs') or use find or while read";

/// The zsh traps: what bash splits or leaves literal, zsh keeps whole or aborts on.
fn zsh_traps(cmd: &[Word], ctx: &mut Ctx, dirs: &[Dir]) {
    let first = cmd[0].text.as_str();
    let for_in = first == "for"
        && cmd.get(2).is_some_and(|w| w.text == "in")
        && cmd.iter().skip(3).any(|w| {
            w.scalar.as_ref().is_some_and(|s| {
                !s.is_empty() && !ctx.arrays.contains(s) && !ctx.plain_scalars.contains(s)
            })
        });
    if for_in {
        ctx.reasons
            .push(format!("word-splitting trap: {FOR_IN_HINT}"));
    }
    let skip = if first == "for" { 3 } else { 1 };
    let glob = !["[[", "case"].contains(&first)
        && cmd.iter().skip(skip).any(|w| {
            w.wild
                && !w.dynamic
                && (w.text.starts_with('-')
                    || glob_matches_nothing(&w.text, known_dir(dirs), ctx.home.as_deref()))
        });
    if glob {
        ctx.reasons
            .push(format!("word-splitting trap: {GLOB_HINT}"));
    }
}

fn union(a: &[Dir], b: &[Dir]) -> Vec<Dir> {
    let mut out: Vec<Dir> = Vec::new();
    for d in a.iter().chain(b) {
        if !out.contains(d) {
            out.push(d.clone());
        }
    }
    out
}

fn analyze(script: &str, start_dirs: Vec<Dir>, mut vars: Vars, ctx: &mut Ctx, depth: usize) {
    if depth > MAX_DEPTH {
        ctx.reasons
            .push("nested shell commands are too deep to read".to_owned());
        return;
    }
    let mut lexer = Lexer::new(script);
    let mut dirs = start_dirs;
    let mut chain_base = dirs.clone();
    let mut stack: Vec<(Vec<Dir>, Vec<Dir>)> = Vec::new();
    let mut words: Vec<Word> = Vec::new();
    let mut heredocs: Vec<(String, bool)> = Vec::new();

    while let Some(item) = lexer.next(&vars) {
        let op = match item {
            Item::Word(word) => {
                words.push(word);
                continue;
            }
            Item::Heredoc { text, dynamic } => {
                heredocs.push((text, dynamic));
                continue;
            }
            Item::Op(op) => op,
        };
        if op == "(" {
            if let Some(last) = words.last() {
                let name = last
                    .text
                    .strip_suffix('=')
                    .map(|n| n.strip_suffix('+').unwrap_or(n));
                if let Some(name) = name.filter(|n| is_name(n)) {
                    if !last.quoted {
                        ctx.arrays.insert(name.to_owned());
                    }
                }
            }
        }
        run_command(
            std::mem::take(&mut words),
            std::mem::take(&mut heredocs),
            &mut dirs,
            &mut vars,
            ctx,
            depth,
        );
        if op == "(" {
            stack.push((dirs.clone(), chain_base.clone()));
            chain_base = dirs.clone();
            continue;
        }
        if op == ")" {
            if let Some((saved_dirs, saved_base)) = stack.pop() {
                dirs = saved_dirs;
                chain_base = saved_base;
            }
            continue;
        }
        // A pipeline binds tighter than && and ||: `cd T && a | b` runs b only after cd succeeded.
        if op == "&&" || op == "|" {
            continue;
        }
        dirs = union(&dirs, &chain_base);
        if op != "||" {
            chain_base = dirs.clone();
        }
    }
    run_command(words, heredocs, &mut dirs, &mut vars, ctx, depth);
}

fn run_command(
    current: Vec<Word>,
    fed: Vec<(String, bool)>,
    dirs: &mut Vec<Dir>,
    vars: &mut Vars,
    ctx: &mut Ctx,
    depth: usize,
) {
    if current.is_empty() {
        return;
    }
    for w in &current {
        for sub in &w.subs {
            analyze(sub, dirs.clone(), vars.clone(), ctx, depth + 1);
        }
    }
    // An assignment-only command sets shell variables for what follows.
    let assignments = if current[0].text == "export" && !current[0].quoted && current.len() > 1 {
        &current[1..]
    } else {
        &current[..]
    };
    if assignments
        .iter()
        .all(|w| is_assignment(&w.text) && !w.quoted)
    {
        for w in assignments {
            let (name, value) = w.text.split_once('=').unwrap_or((w.text.as_str(), ""));
            let known = !(w.dynamic || w.glob);
            vars.insert(name.to_owned(), known.then(|| value.to_owned()));
            // A literal this command assigned without whitespace or glob characters is one word in bash and zsh.
            if !w.dynamic && is_plain_literal(value) {
                ctx.plain_scalars.insert(name.to_owned());
            } else {
                ctx.plain_scalars.remove(name);
            }
        }
        return;
    }
    let cmd = command_words(&current);
    if cmd.is_empty() {
        return;
    }
    if ctx.traps_on {
        zsh_traps(cmd, ctx, dirs);
    }
    let first = cmd[0].text.as_str();
    if ["for", "case", "select"].contains(&first) {
        return;
    }
    let name = word_base(&cmd[0]);
    if ["cd", "pushd", "popd"].contains(&name) {
        let target = cmd
            .iter()
            .skip(1)
            .find(|w| !(w.text.starts_with('-') && w.text != "-"));
        *dirs = match target {
            _ if name == "popd" => vec![None],
            None => vec![match vars.get(SHELL_HOME) {
                Some(Some(home)) => Some(PathBuf::from(home)),
                _ => None,
            }],
            Some(t) if t.dynamic || t.text == "-" => vec![None],
            Some(t) => change_dir(dirs, t),
        };
        for d in dirs.iter() {
            ctx.note_roots(d);
        }
        return;
    }
    judge_command(cmd, dirs, vars, ctx, depth, &fed);
}

/// The directories after moving from each of `dirs` to `target` (a `cd` or `git -C`).
fn change_dir(dirs: &[Dir], target: &Word) -> Vec<Dir> {
    if target.dynamic {
        return vec![None];
    }
    if Path::new(&target.text).is_absolute() {
        return vec![Some(normalize(Path::new(&target.text)))];
    }
    let moved: Vec<Dir> = dirs
        .iter()
        .map(|d| d.as_ref().map(|d| resolve(d, &target.text)))
        .collect();
    union(&moved, &[])
}

/// Where an operand points from each directory: `None` when it cannot be resolved.
fn resolve_in(dirs: &[Dir], w: &Word) -> Vec<Option<PathBuf>> {
    if w.dynamic {
        return vec![None];
    }
    if Path::new(&w.text).is_absolute() {
        return vec![Some(normalize(Path::new(&w.text)))];
    }
    dirs.iter()
        .map(|d| d.as_ref().map(|d| resolve(d, &w.text)))
        .collect()
}

fn refuse(ctx: &mut Ctx, form: &str, root: Option<&Path>) {
    ctx.reasons.push(match root {
        Some(root) => format!(
            "{form} would delete inside the main checkout {}",
            root.display()
        ),
        None => format!(
            "{form}: the directory or operand cannot be resolved, so it may run in a main checkout"
        ),
    });
}

/// Refuses `form` when any directory it may run in is a main checkout or unknown; `computed` says the operand itself
/// is what could not be read.
fn refuse_in_main(ctx: &mut Ctx, form: &str, in_dirs: &[Dir], computed: bool) {
    for d in in_dirs {
        let Some(d) = d else {
            refuse(ctx, form, None);
            return;
        };
        if let Some(root) = main_checkout_containing(d) {
            if computed {
                ctx.reasons.push(format!(
                    "{form}: its target cannot be resolved and it may run in the main checkout {}",
                    root.display()
                ));
            } else {
                refuse(ctx, form, Some(&root));
            }
            return;
        }
    }
}

/// An operand that does not resolve: a relative path from an unknown directory is refused; a computed path can be
/// anything, so it is refused wherever the command may run in a main checkout.
fn refuse_unresolved(ctx: &mut Ctx, form: &str, word: &Word, dirs: &[Dir]) {
    if word.dynamic {
        refuse_in_main(ctx, form, dirs, true);
    } else {
        refuse(ctx, form, None);
    }
}

fn is_shell_c_flag(text: &str) -> bool {
    text.len() > 1
        && text.starts_with('-')
        && text[1..].chars().all(|c| c.is_ascii_alphabetic())
        && text[1..].contains('c')
}

fn is_short_flags(text: &str) -> bool {
    text.len() > 1 && text.starts_with('-') && text[1..].chars().all(|c| c.is_ascii_alphabetic())
}

/// The command xargs or find -exec runs: true when it is `rm` (after wrappers such as sudo); a shell with -c is
/// judged as a command of its own here, so its computed operands are refused.
fn runs_rm(words: &[Word], dirs: &[Dir], vars: &Vars, ctx: &mut Ctx, depth: usize) -> bool {
    let inner = command_words(words);
    let Some(first) = inner.first() else {
        return false;
    };
    if word_base(first) == "rm" {
        return true;
    }
    if SHELLS.contains(&word_base(first)) {
        judge_command(inner, dirs, vars, ctx, depth + 1, &[]);
    }
    false
}

fn judge_command(
    cmd: &[Word],
    dirs: &[Dir],
    vars: &Vars,
    ctx: &mut Ctx,
    depth: usize,
    heredocs: &[(String, bool)],
) {
    let name = word_base(&cmd[0]).to_owned();
    let args = &cmd[1..];

    if SHELLS.contains(&name.as_str()) {
        let at = args.iter().position(|w| is_shell_c_flag(&w.text));
        // The script: the -c operand, else a heredoc or here-string fed to the shell. A script file operand is not
        // read; a shell left reading its script from a pipe is refused in a main checkout.
        let script: Option<(String, bool)> = match at {
            Some(at) => args.get(at + 1).map(|w| (w.text.clone(), w.dynamic)),
            None => heredocs.last().cloned(),
        };
        if let Some((text, dynamic)) = script {
            if dynamic {
                refuse_in_main(ctx, &format!("{name} with a computed script"), dirs, true);
            } else {
                // The operand runs in the shell it names: bash and sh split and pass unmatched globs as bash does, so
                // only an explicit zsh keeps the zsh traps.
                let saved = ctx.traps_on;
                if name != "zsh" {
                    ctx.traps_on = false;
                }
                analyze(&text, dirs.to_vec(), vars.clone(), ctx, depth + 1);
                ctx.traps_on = saved;
            }
        } else if at.is_none() && !args.iter().any(|w| !w.text.starts_with('-')) {
            refuse_in_main(
                ctx,
                &format!("{name} reading its script from standard input"),
                dirs,
                true,
            );
        }
        return;
    }
    if name == "eval" {
        if args.iter().any(|w| w.dynamic) {
            refuse_in_main(ctx, "eval of a computed string", dirs, true);
        } else {
            let text: Vec<&str> = args.iter().map(|w| w.text.as_str()).collect();
            analyze(&text.join(" "), dirs.to_vec(), vars.clone(), ctx, depth + 1);
        }
        return;
    }
    if name == "git" {
        let mut git_dirs = dirs.to_vec();
        let mut k = 0;
        while k < args.len() && args[k].text.starts_with('-') {
            let opt = args[k].text.as_str();
            if (opt == "-C" || opt == "--work-tree") && k + 1 < args.len() {
                git_dirs = change_dir(&git_dirs, &args[k + 1]);
                k += 2;
                continue;
            }
            if let Some(tree) = opt.strip_prefix("--work-tree=") {
                let word = Word {
                    text: tree.to_owned(),
                    ..args[k].clone()
                };
                git_dirs = change_dir(&git_dirs, &word);
                k += 1;
                continue;
            }
            k += if ["-c", "--git-dir", "--namespace"].contains(&opt) {
                2
            } else {
                1
            };
        }
        if args.get(k).map(|w| w.text.as_str()) != Some("clean") {
            return;
        }
        let refused = args[k + 1..]
            .iter()
            .any(|w| is_short_flags(&w.text) && w.text.contains(['x', 'X']));
        if refused {
            refuse_in_main(ctx, "git clean -x/-X", &git_dirs, false);
        }
        return;
    }
    if name == "xargs" {
        let mut k = 0;
        while k < args.len() && args[k].text.starts_with('-') {
            k += if XARGS_ARG_OPTIONS.contains(&args[k].text.as_str()) {
                2
            } else {
                1
            };
        }
        if runs_rm(args.get(k..).unwrap_or(&[]), dirs, vars, ctx, depth) {
            refuse_in_main(ctx, "xargs rm", dirs, false);
        }
        return;
    }
    if name == "find" {
        let mut deletes = args.iter().any(|w| w.text == "-delete");
        for k in 0..args.len() {
            if !["-exec", "-execdir", "-ok", "-okdir"].contains(&args[k].text.as_str()) {
                continue;
            }
            let end = (k + 1..args.len())
                .find(|&j| args[j].text == ";" || args[j].text == "+")
                .unwrap_or(args.len());
            if runs_rm(&args[k + 1..end], dirs, vars, ctx, depth) {
                deletes = true;
            }
        }
        if !deletes {
            return;
        }
        let mut k = 0;
        while k < args.len() && is_find_global_option(&args[k].text) {
            k += 1;
        }
        if args.get(k).is_some_and(|w| w.text == "-D") {
            k += 2;
        }
        let mut starts: Vec<Word> = Vec::new();
        while k < args.len() && !args[k].text.starts_with(['-', '(', '!', ')']) {
            starts.push(args[k].clone());
            k += 1;
        }
        if starts.is_empty() {
            starts.push(Word {
                text: ".".to_owned(),
                ..Word::default()
            });
        }
        for start in &starts {
            let word = if start.glob {
                Word {
                    text: static_part(&start.text),
                    ..start.clone()
                }
            } else {
                start.clone()
            };
            for target in resolve_in(dirs, &word) {
                let Some(target) = target else {
                    let shown = if start.text.is_empty() {
                        "of a computed path"
                    } else {
                        start.text.as_str()
                    };
                    refuse_unresolved(ctx, &format!("find {shown} -delete"), &word, dirs);
                    continue;
                };
                let t = canonical(&target);
                let root = main_checkout_containing(&t).or_else(|| ctx.root_below(&t));
                if let Some(root) = root {
                    refuse(ctx, &format!("find {} -delete", start.text), Some(&root));
                }
            }
        }
        return;
    }
    if name == "rm" {
        let mut recursive = false;
        let mut operands: Vec<&Word> = Vec::new();
        let mut end_of_options = false;
        for w in args {
            if !end_of_options && w.text == "--" {
                end_of_options = true;
                continue;
            }
            if !end_of_options && w.text.starts_with("--") {
                if w.text == "--recursive" {
                    recursive = true;
                }
                continue;
            }
            if !end_of_options && is_short_flags(&w.text) {
                if w.text.contains(['r', 'R']) {
                    recursive = true;
                }
                continue;
            }
            operands.push(w);
        }
        if !recursive {
            return;
        }
        for operand in operands {
            let word = if operand.glob {
                Word {
                    text: static_part(&operand.text),
                    ..operand.clone()
                }
            } else {
                operand.clone()
            };
            for target in resolve_in(dirs, &word) {
                let Some(target) = target else {
                    let shown = if operand.text.is_empty() {
                        "of a computed path"
                    } else {
                        operand.text.as_str()
                    };
                    refuse_unresolved(ctx, &format!("rm -r {shown}"), &word, dirs);
                    continue;
                };
                let t = canonical(&target);
                let form = format!("rm -r {}", operand.text);
                if is_main_checkout_root(&t) {
                    refuse(ctx, &form, Some(&t));
                    continue;
                }
                let parent = t.parent().map(Path::to_path_buf);
                let runtime_dir = t
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| RUNTIME_DIRS.contains(&n));
                if let Some(parent) = parent.filter(|p| runtime_dir && is_main_checkout_root(p)) {
                    refuse(ctx, &form, Some(&parent));
                    continue;
                }
                if let Some(above) = ctx.root_below(&t) {
                    refuse(ctx, &form, Some(&above));
                }
            }
        }
    }
}

fn is_find_global_option(text: &str) -> bool {
    matches!(text, "-H" | "-L" | "-P")
        || (text.len() == 3 && text.starts_with("-O") && text.as_bytes()[2].is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lexer_reads_words_operators_and_heredoc_bodies() {
        let mut lexer = Lexer::new("bash <<<'rm' && echo \"$HOME\" # c\nls > x");
        let mut vars = Vars::new();
        vars.insert(SHELL_HOME.into(), Some("/h".into()));
        let mut seen = Vec::new();
        while let Some(item) = lexer.next(&vars) {
            seen.push(match item {
                Item::Word(w) => format!("w:{}", w.text),
                Item::Op(op) => format!("o:{}", op.escape_default()),
                Item::Heredoc { text, .. } => format!("h:{text}"),
            });
        }
        assert_eq!(
            seen,
            ["w:bash", "h:rm", "o:&&", "w:echo", "w:/h", "o:\\n", "w:ls"]
        );
    }

    #[test]
    fn a_wildcard_matches_like_a_shell_glob_segment() {
        let m = |p: &str, n: &str| {
            wildcard_match(
                &p.chars().collect::<Vec<_>>(),
                &n.chars().collect::<Vec<_>>(),
            )
        };
        assert!(
            m("*.rs", "lib.rs")
                && m("a?.no", "ab.no")
                && m("*", "x")
                && !m("*.rs", "lib.mjs")
                && !m("a?", "a")
        );
    }
}
