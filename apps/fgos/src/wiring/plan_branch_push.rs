//! `fgos plan-branch-push`: the lead's one push (`git.plan-branch-push`), thin wiring over the Git port's leased
//! branch push. It takes no ref: the branch it sends is the one checked out where the head runs (the head's own cwd
//! the supervisor hands a forwarded verb, else this process's), and only `<plan slug>/plan` qualifies, so a lead can
//! publish its own rebased plan branch and nothing else.
//!
//! The lease is the tip the caller last saw, its remote-tracking ref `refs/remotes/origin/<branch>`: the push
//! rewrites the remote branch only while it still sits there, and a moved remote is refused. A branch the remote does
//! not hold yet is created by a plain push. After an acknowledged push the tracking ref is refreshed, so the next
//! rebase and push lease against the tip just sent.

use fgos_git::{
    wal, GitDriver, HeadFact, Inspect, Oid, RefMapping, RefName, Remote, RemoteGrant, ResolveRepo,
};
use fgos_host_runtime::{
    CategorisedRefusal, ContractRef, EventSink, HostInvocation, InvocationControl, OperationId,
    OperationProvider, OperationRequest, ProviderDescriptor, ProviderError, ProviderLifecycle,
    ProviderOutcome,
};
use serde_json::{json, Value};
use std::borrow::Cow;
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;

pub const OPERATION_ID: &str = "git.plan-branch-push";

pub const DESCRIPTOR: ProviderDescriptor = ProviderDescriptor {
    provider_id: Cow::Borrowed(OPERATION_ID),
    operation_id: OperationId::from_static(OPERATION_ID),
    component_class: Cow::Borrowed("git"),
    mechanism: Cow::Borrowed("builtin"),
    lifecycle: ProviderLifecycle::Singleton,
    request_contract: ContractRef::from_static("git.plan-branch-push.request", "1.0.0"),
    outcome_contract: ContractRef::from_static("git.plan-branch-push.outcome", "1.0.0"),
    allowed_hosts: &["cli"],
    allowed_modes: &["sync"],
    capabilities: &[],
    replacement: None,
    concurrency: None,
    health: None,
};

const VERB: &str = "plan-branch-push";

/// One call: where the head runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushCall {
    pub cwd: PathBuf,
}

fn refused(code: &'static str, message: impl Into<String>) -> CategorisedRefusal {
    CategorisedRefusal::new(code, format!("{VERB}: {}", message.into()))
}

/// Reads a call (`args[0]` is the verb). The verb names no ref, so a positional is refused: the branch is never the
/// caller's to choose.
pub fn project_push_request(args: &[OsString]) -> Result<PushCall, CategorisedRefusal> {
    let call = crate::routing::Call::new(args);
    if !call.parsed().positional.is_empty() {
        return Err(refused(
            "validation",
            "takes no argument: it pushes the plan branch checked out where you run",
        ));
    }
    let cwd = std::env::var_os(fgos_run_supervisor::head_request::HEAD_CWD_ENV)
        .map(PathBuf::from)
        .map_or_else(std::env::current_dir, Ok)
        .map_err(|e| {
            refused(
                "validation",
                format!("the current directory cannot be read: {e}"),
            )
        })?;
    Ok(PushCall { cwd })
}

/// The branch of a `<plan slug>/plan` checkout: `slug/plan` with one non-empty slug and no further slash.
pub fn plan_branch(head: &HeadFact) -> Result<String, CategorisedRefusal> {
    let HeadFact::Attached { target, .. } = head else {
        return Err(refused("precondition", "this checkout is not on a branch"));
    };
    target
        .as_str()
        .strip_prefix("refs/heads/")
        .filter(|name| {
            name.strip_suffix("/plan")
                .is_some_and(|slug| !slug.is_empty() && !slug.contains('/'))
        })
        .map(str::to_owned)
        .ok_or_else(|| {
            refused(
                "precondition",
                format!(
                    "{} is not a plan branch: only <plan slug>/plan may be pushed",
                    target.as_str()
                ),
            )
        })
}

/// What the push needs beyond the call: the machine state root the Git port journals under and the writer it records.
pub struct PushContext {
    pub state_root: PathBuf,
    pub writer: String,
}

impl PushContext {
    fn current() -> Self {
        Self {
            state_root: fgos_holder_lock::state_root().0,
            writer: super::git_incidents::own_writer(),
        }
    }
}

fn git_refusal(e: fgos_git::OperationError) -> CategorisedRefusal {
    refused(
        "precondition",
        super::git_incidents::describe_operation_error(&e),
    )
}

fn name(text: String) -> Result<RefName, CategorisedRefusal> {
    RefName::parse(&text).map_err(|e| refused("precondition", e.to_string()))
}

/// Runs one push; the answer is the JSON `data` of the envelope.
pub fn run(call: &PushCall, context: &PushContext) -> Result<Value, CategorisedRefusal> {
    let driver = GitDriver::new(&context.state_root).map_err(git_refusal)?;
    let repo = match driver
        .resolve_repo(Path::new(&call.cwd), Path::new(&call.cwd))
        .map_err(git_refusal)?
    {
        ResolveRepo::Repository(repo) => repo,
        ResolveRepo::NotARepository => {
            return Err(refused(
                "precondition",
                format!("\"{}\" is not a repository", call.cwd.display()),
            ))
        }
    };
    let branch = plan_branch(&driver.resolve_head(&repo).map_err(git_refusal)?)?;
    let local = name(format!("refs/heads/{branch}"))?;
    let tracking = name(format!("refs/remotes/origin/{branch}"))?;
    let grant = RemoteGrant {
        name: "origin".to_owned(),
        pinned_url: Inspect::remote_url(&driver, &repo, "origin").map_err(git_refusal)?,
    };
    let mapping = RefMapping {
        source: local,
        destination: name(format!("refs/heads/{branch}"))?,
    };
    let seen: Option<Oid> = driver
        .resolve_commit_ref(&repo, tracking.as_str())
        .map_err(git_refusal)?;
    let operation_id = wal::operation_id("plan-push");
    let receipt = match &seen {
        Some(expected) => driver.push_branch_with_lease(
            &repo,
            vec![],
            &grant,
            &mapping,
            expected,
            &context.writer,
            &operation_id,
        ),
        None => driver.push_refs(
            &repo,
            vec![],
            &grant,
            std::slice::from_ref(&mapping),
            &context.writer,
            &operation_id,
        ),
    }
    .map_err(git_refusal)?;
    match receipt.remote {
        Remote::Acknowledged => {}
        Remote::Rejected => {
            return Err(refused(
                "precondition",
                format!(
                    "origin/{branch} moved since you last saw it (or cannot take this branch): nothing was sent. Fetch it, rebase, and push again"
                ),
            ))
        }
        _ => {
            return Err(refused(
                "precondition",
                format!("the push of {branch} has an unknown outcome: run `fgos git recover`"),
            ))
        }
    }
    // Refresh the tracking ref so the next lease is this tip; a failure here only leaves the lease stale (the next
    // push is refused, never wrong), so it is reported, not raised.
    let refreshed = driver
        .fetch_refs(
            &repo,
            vec![],
            &grant,
            &[RefMapping {
                source: mapping.destination.clone(),
                destination: tracking,
            }],
            &context.writer,
            &wal::operation_id("plan-fetch"),
        )
        .is_ok();
    Ok(json!({
        "branch": branch,
        "leased": seen.map(|oid| oid.as_str().to_owned()),
        "operationId": operation_id,
        "trackingRefreshed": refreshed,
    }))
}

pub struct PlanBranchPushProvider {
    descriptor: ProviderDescriptor,
}

impl PlanBranchPushProvider {
    pub fn new() -> Self {
        Self {
            descriptor: DESCRIPTOR,
        }
    }
}

impl Default for PlanBranchPushProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationProvider for PlanBranchPushProvider {
    fn descriptor(&self) -> &ProviderDescriptor {
        &self.descriptor
    }

    fn invoke<'a>(
        &'a self,
        _invocation: &'a HostInvocation,
        request: OperationRequest,
        _control: InvocationControl,
        events: &'a dyn EventSink,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderOutcome, ProviderError>> + Send + 'a>> {
        Box::pin(async move {
            events.record_event(&format!("{OPERATION_ID}.invoked"));
            let call = request
                .input
                .downcast_ref::<PushCall>()
                .ok_or_else(|| ProviderError::SemanticValidation("input is not PushCall".into()))?;
            let output: Box<dyn std::any::Any + Send> = match run(call, &PushContext::current()) {
                Ok(data) => Box::new(data),
                Err(refusal) => Box::new(refusal),
            };
            Ok(ProviderOutcome::completed(
                self.descriptor.outcome_contract.clone(),
                output,
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    //! The owning proof of the verb's rule on real Git: only `<plan slug>/plan` is sent, with the lease of the
    //! remote-tracking tip. The leased transfer itself is owned by `packages/git/rust/tests/refs_remote.rs`.
    use super::*;
    use std::process::Command;

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.test"])
            .args(args)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }

    struct Fixture {
        root: PathBuf,
        work: PathBuf,
        bare: PathBuf,
        context: PushContext,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    /// A clone of a bare remote, on `x-plan/plan` that the remote already holds, with the activation fence every
    /// WAL-writing Git door requires.
    fn plan_clone(name: &str) -> Fixture {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-planpush-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (bare, work, state) = (root.join("bare.git"), root.join("work"), root.join("state"));
        std::fs::create_dir_all(&work).unwrap();
        fgos_holder_lock::state_root::create_state_root(&state).unwrap();
        git(&root, &["init", "-q", "--bare", "-b", "main", "bare.git"]);
        let fence = work.join(".fgos/locks/activation.lock");
        std::fs::create_dir_all(&fence).unwrap();
        std::fs::write(
            fence.join("TOMBSTONE"),
            r#"{"lock":"activation","by":"fgos git","at":"fixture"}"#,
        )
        .unwrap();
        git(&work, &["init", "-q", "-b", "main"]);
        git(&work, &["remote", "add", "origin", bare.to_str().unwrap()]);
        for (file, text) in [("one", "1"), ("two", "2")] {
            std::fs::write(work.join(file), text).unwrap();
            git(&work, &["add", file]);
            git(&work, &["commit", "-q", "-m", file]);
        }
        git(&work, &["checkout", "-q", "-b", "x-plan/plan"]);
        git(&work, &["push", "-q", "origin", "x-plan/plan"]);
        git(&work, &["fetch", "-q", "origin"]);
        let work = std::fs::canonicalize(&work).unwrap();
        Fixture {
            root,
            work,
            bare,
            context: PushContext {
                state_root: state,
                writer: "fixture".to_owned(),
            },
        }
    }

    fn call(f: &Fixture) -> PushCall {
        PushCall {
            cwd: f.work.clone(),
        }
    }

    #[test]
    fn only_a_plan_slug_branch_is_a_plan_branch() {
        let oid = Oid::parse(&"a".repeat(40), fgos_git::ObjectFormat::Sha1).unwrap();
        let on = |branch: &str| HeadFact::Attached {
            target: RefName::parse(&format!("refs/heads/{branch}")).unwrap(),
            commit: oid.clone(),
        };
        assert_eq!(plan_branch(&on("x-plan/plan")).unwrap(), "x-plan/plan");
        for other in ["main", "plan", "a/b/plan", "x/plan-2", "x/plan/y"] {
            assert!(plan_branch(&on(other)).is_err(), "{other}");
        }
        assert!(plan_branch(&HeadFact::Detached { commit: oid }).is_err());
    }

    #[test]
    fn a_rebased_plan_branch_is_sent_while_the_remote_sits_on_the_tip_the_caller_saw() {
        let f = plan_clone("rebased");
        git(&f.work, &["reset", "-q", "--hard", "HEAD~1"]);
        std::fs::write(f.work.join("three"), "3").unwrap();
        git(&f.work, &["add", "three"]);
        git(&f.work, &["commit", "-q", "-m", "three"]);
        let tip = git(&f.work, &["rev-parse", "HEAD"]);
        let done = run(&call(&f), &f.context).expect("pushed");
        assert_eq!(git(&f.bare, &["rev-parse", "refs/heads/x-plan/plan"]), tip);
        assert_eq!(done["branch"], "x-plan/plan");
        assert_eq!(
            git(&f.work, &["rev-parse", "refs/remotes/origin/x-plan/plan"]),
            tip,
            "the next lease is the tip just sent"
        );
    }

    #[test]
    fn a_remote_branch_that_moved_is_refused_and_left_alone() {
        let f = plan_clone("moved");
        let other = f.root.join("other");
        git(&f.root, &["clone", "-q", f.bare.to_str().unwrap(), "other"]);
        git(&other, &["checkout", "-q", "x-plan/plan"]);
        std::fs::write(other.join("theirs"), "x").unwrap();
        git(&other, &["add", "theirs"]);
        git(&other, &["commit", "-q", "-m", "theirs"]);
        git(&other, &["push", "-q", "origin", "x-plan/plan"]);
        let theirs = git(&f.bare, &["rev-parse", "refs/heads/x-plan/plan"]);
        git(&f.work, &["reset", "-q", "--hard", "HEAD~1"]);
        let refusal = run(&call(&f), &f.context).unwrap_err();
        assert!(
            refusal.message.contains("moved since"),
            "{}",
            refusal.message
        );
        assert_eq!(
            git(&f.bare, &["rev-parse", "refs/heads/x-plan/plan"]),
            theirs
        );
    }

    #[test]
    fn a_checkout_that_is_not_on_a_plan_branch_sends_nothing() {
        let f = plan_clone("trunk");
        git(&f.work, &["checkout", "-q", "main"]);
        let refusal = run(&call(&f), &f.context).unwrap_err();
        assert!(
            refusal.message.contains("not a plan branch"),
            "{}",
            refusal.message
        );
        assert!(git(&f.bare, &["branch", "--list", "main"]).is_empty());
    }
}
