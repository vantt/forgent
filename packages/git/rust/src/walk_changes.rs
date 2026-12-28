//! `walk_changes`: the one history read door. It answers which commits changed a path set, since a point, with each
//! commit's times, first parent and changed paths (status, rename source). One bounded `git log` through the hardened
//! driver; a read, so no lock and no WAL entry.
use crate::{
    driver::Policy,
    inspect::{literal_prefix, records},
    *,
};
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    time::Duration,
};

const MAX_COMMITS_CEILING: usize = 1_000_000;
const MAX_BYTES_CEILING: usize = 256 * 1024 * 1024;
const MAX_PATHS: usize = 1024;
/// The header `parse` reads.
const HEADER_FORMAT: &str = "--format=%x01%H%x00%P%x00%at%x00%ct";

/// Where the walk stops.
#[derive(Debug, Clone)]
pub enum Since {
    /// Commits reachable from the tips but not from this commit.
    Commit(Oid),
    /// Commits committed at or after this instant, in seconds since the epoch.
    Instant(i64),
}

/// A request for `GitDriver::walk_changes`. `paths` are literal repository-relative prefixes, at least one.
/// `max_commits` bounds the commits returned (the newest are kept and the answer says it was cut); `max_bytes`
/// bounds git's output, and exceeding it is the named error `walk-changes-output-bound`.
#[derive(Debug, Clone)]
pub struct WalkChanges<'a> {
    pub tips: &'a [Oid],
    /// Follow only first parents; a merge then reports its changes against its first parent. Otherwise every
    /// reachable commit is walked and a merge reports none, its parents' commits being walked on their own.
    pub first_parent: bool,
    pub since: Option<Since>,
    pub paths: &'a [&'a str],
    /// Report a rename once under its new path with its source in `from`; otherwise both paths appear alone.
    pub renames: bool,
    pub max_commits: usize,
    pub max_bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PathChange {
    pub path: Vec<u8>,
    /// The status letter: one of `A C D M T U X B`, or `R` for a rename (only with `renames`).
    pub status: u8,
    pub from: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangedCommit {
    pub oid: Oid,
    /// The first parent; none for a root commit.
    pub parent: Option<Oid>,
    pub author_time: i64,
    pub commit_time: i64,
    /// Only the changes inside the requested paths; never empty.
    pub changes: Vec<PathChange>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangedCommits {
    /// Newest first.
    pub commits: Vec<ChangedCommit>,
    /// The commit bound stopped the walk before the since point: older matching commits exist.
    pub truncated: bool,
}

impl GitDriver {
    pub fn walk_changes(
        &self,
        repo: &RepoHandle,
        request: &WalkChanges<'_>,
    ) -> Result<ChangedCommits> {
        if request.tips.is_empty() {
            return Ok(ChangedCommits {
                commits: Vec::new(),
                truncated: false,
            });
        }
        if request.max_commits == 0
            || request.max_commits > MAX_COMMITS_CEILING
            || request.max_bytes == 0
            || request.max_bytes > MAX_BYTES_CEILING
            || request.paths.is_empty()
            || request.paths.len() > MAX_PATHS
        {
            return Err(failure("invalid-walk-changes-bounds"));
        }
        for oid in request.tips.iter().chain(match &request.since {
            Some(Since::Commit(oid)) => Some(oid),
            _ => None,
        }) {
            Oid::parse(oid.as_str(), repo.object_format())
                .map_err(|_| failure("object-format-mismatch"))?;
        }
        let mut args: Vec<String> = ["log", "--no-color", "--no-ext-diff", "--no-textconv"]
            .map(String::from)
            .into();
        args.push("-z".into());
        args.push("--root".into());
        args.push("--name-status".into());
        args.push(if request.renames {
            "--find-renames".into()
        } else {
            "--no-renames".into()
        });
        args.push(if request.first_parent {
            "--first-parent".into()
        } else {
            "--full-history".into()
        });
        args.push(HEADER_FORMAT.into());
        args.push(format!("--max-count={}", request.max_commits + 1));
        if let Some(Since::Instant(seconds)) = &request.since {
            args.push(format!("--since-as-filter={seconds}"));
        }
        args.extend(request.tips.iter().map(|t| t.as_str().to_owned()));
        if let Some(Since::Commit(oid)) = &request.since {
            args.push(format!("^{}", oid.as_str()));
        }
        args.push("--".into());
        for path in request.paths {
            args.push(format!(":(literal){}", literal_prefix(path)?));
        }
        let out = self.history_log(repo, &args, request.max_bytes)?;
        // Git's bound counts every header it prints, merges included, so truncation is judged on headers.
        let mut headers = parse(repo, &out)?;
        let truncated = headers.len() > request.max_commits;
        headers.truncate(request.max_commits);
        let commits = headers.into_iter().flatten().collect();
        Ok(ChangedCommits { commits, truncated })
    }

    /// For every file under `prefix` that the history of `tip` ever created: the commit that created it, one that
    /// holds the file while none of its parents does (a merge that adds it itself counts). A rename creates the
    /// new path. A path created more than once (deleted and added again, or on two branches) answers the creating
    /// commit that a breadth-first walk of the parents from `tip` reaches last. One `git log`, plus one `git
    /// rev-list` only when some path was created more than once.
    pub fn creating_commits(
        &self,
        repo: &RepoHandle,
        tip: &Oid,
        prefix: &str,
    ) -> Result<BTreeMap<Vec<u8>, Oid>> {
        Oid::parse(tip.as_str(), repo.object_format())
            .map_err(|_| failure("object-format-mismatch"))?;
        // A shallow boundary reads as a root, which would look like the creation of every file in it.
        if repo.layout.shallow {
            return Err(failure("shallow-history-incomplete"));
        }
        let mut args: Vec<String> = [
            "log",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "-z",
            "--root",
            "--name-status",
            "--no-renames",
            "--full-history",
            "--diff-merges=combined",
            "--diff-filter=A",
            HEADER_FORMAT,
        ]
        .map(String::from)
        .into();
        args.push(tip.as_str().to_owned());
        args.push("--".into());
        args.push(format!(":(literal){}", literal_prefix(prefix)?));
        let out = self.history_log(repo, &args, MAX_BYTES_CEILING)?;
        let mut added: BTreeMap<Vec<u8>, Vec<Oid>> = BTreeMap::new();
        for commit in parse(repo, &out)?.into_iter().flatten() {
            for change in commit.changes {
                added
                    .entry(change.path)
                    .or_default()
                    .push(commit.oid.clone());
            }
        }
        let distance = if added.values().any(|commits| commits.len() > 1) {
            self.walk_order(repo, tip)?
        } else {
            HashMap::new()
        };
        Ok(added
            .into_iter()
            .filter_map(|(path, commits)| {
                commits
                    .into_iter()
                    .max_by_key(|oid| distance.get(oid.as_str()).copied())
                    .map(|oid| (path, oid))
            })
            .collect())
    }

    /// The position of every commit of `tip`'s history in a breadth-first walk of its parents.
    fn walk_order(&self, repo: &RepoHandle, tip: &Oid) -> Result<HashMap<String, usize>> {
        let args = ["rev-list", "--parents", tip.as_str()].map(String::from);
        let out = self.history_log(repo, &args, MAX_BYTES_CEILING)?;
        let text = std::str::from_utf8(&out).map_err(|_| failure("invalid-utf8"))?;
        let parents: HashMap<&str, Vec<&str>> = text
            .lines()
            .filter_map(|line| {
                let mut ids = line.split(' ');
                ids.next().map(|id| (id, ids.collect()))
            })
            .collect();
        let mut order = HashMap::new();
        let mut pending = VecDeque::from([tip.as_str()]);
        while let Some(oid) = pending.pop_front() {
            if order.contains_key(oid) {
                continue;
            }
            order.insert(oid.to_owned(), order.len());
            pending.extend(parents.get(oid).into_iter().flatten().copied());
        }
        Ok(order)
    }

    /// One bounded history read; its standard output.
    fn history_log(&self, repo: &RepoHandle, args: &[String], max_bytes: usize) -> Result<Vec<u8>> {
        let argv: Vec<&str> = args.iter().map(String::as_str).collect();
        self.require_floor()?;
        self.preflight(repo)?;
        let out = self.invoke(
            Some(repo),
            repo.trusted_main_root(),
            &argv,
            Policy::Inspect,
            None,
            true,
            max_bytes,
            Duration::from_secs(120),
        );
        let out = match out {
            Ok(out) => out,
            Err(e) if e.cause == "git-output-limit" => {
                return Err(failure("walk-changes-output-bound"))
            }
            Err(e) => return Err(e),
        };
        if !out.success {
            return Err(out.error("git-command-failed"));
        }
        Ok(out.stdout)
    }
}

/// `\x01 oid NUL parents NUL author-time NUL committer-time NUL`, then `status NUL path NUL [path NUL]` entries
/// (the first status token carries the format's newline). A header with no entries inside the paths (a merge) yields `None` but still counts against the bound.
fn parse(repo: &RepoHandle, bytes: &[u8]) -> Result<Vec<Option<ChangedCommit>>> {
    let bad = || failure("invalid-walk-changes-protocol");
    let tokens = records(bytes.strip_suffix(b"\n").unwrap_or(bytes))?;
    let mut rest = tokens.as_slice();
    let mut commits = Vec::new();
    while let Some((head, tail)) = rest.split_first() {
        let oid = head.strip_prefix(&[1u8]).ok_or_else(bad)?;
        let [parents, author, committer, tail @ ..] = tail else {
            return Err(bad());
        };
        rest = tail;
        // A combined diff (a merge) puts an empty record before its entries.
        if rest.first().is_some_and(|token| token.is_empty()) {
            rest = &rest[1..];
        }
        let mut changes = Vec::new();
        while let Some((status, tail)) = rest.split_first() {
            if status.first() == Some(&1) {
                break;
            }
            let status = status.strip_prefix(b"\n").unwrap_or(status);
            let renamed = matches!(status.first(), Some(b'R') | Some(b'C'))
                && status.len() > 1
                && status[1..].iter().all(u8::is_ascii_digit);
            let arity = if renamed { 2 } else { 1 };
            if tail.len() < arity
                || tail[..arity].iter().any(|p| p.is_empty())
                || (!renamed
                    && !(status.len() == 1 && b"ACDMTUXB".contains(&status[0]))
                    // A combined diff has one letter per parent.
                    && !(status.len() > 1 && status.iter().all(|b| *b == b'A')))
            {
                return Err(bad());
            }
            changes.push(PathChange {
                path: tail[arity - 1].to_vec(),
                status: status[0],
                from: renamed.then(|| tail[0].to_vec()),
            });
            rest = &tail[arity..];
        }
        if changes.is_empty() {
            commits.push(None);
            continue;
        }
        let parse_oid = |raw: &[u8]| {
            std::str::from_utf8(raw)
                .ok()
                .and_then(|text| Oid::parse(text, repo.object_format()).ok())
                .ok_or_else(bad)
        };
        let seconds = |raw: &[u8]| {
            std::str::from_utf8(raw)
                .ok()
                .and_then(|text| text.parse::<i64>().ok())
                .ok_or_else(bad)
        };
        commits.push(Some(ChangedCommit {
            oid: parse_oid(oid)?,
            parent: parents
                .split(|b| *b == b' ')
                .find(|p| !p.is_empty())
                .map(parse_oid)
                .transpose()?,
            author_time: seconds(author)?,
            commit_time: seconds(committer)?,
            changes,
        }));
    }
    Ok(commits)
}
