---
id: ds-nml4ugmpgw
title: "Discovery: The scratch-root timer guard compares a resolved project root with unresolved scratch roots, so it never fires on macOS or under a symlinked TMPDIR"
status: settled
source:
  - p-wpobsx44rc
created: 2026-12-24
case: wf-run-1798108492148-983e8b3d
---

# Discovery: The scratch-root timer guard compares a resolved project root with unresolved scratch roots, so it never fires on macOS or under a symlinked TMPDIR

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The scratch-root guard compares unresolved paths. Done when settles the scope, and no open point needs an owner decision.

## 4. Quyết định đã chốt

**D1**

> Canonicalize (falling back to the raw path) the project root, home and each scratch root at comparison time inside is_scratch_project; leave the stored Host fields as given, because home also builds unit paths and the state-root comparison.

**D2**

> Ignore a TMPDIR that resolves to the filesystem root.

**D3**

> Removing a timer installed before the guard for a project that still exists is outside this item: it is named under Why but is not in Done when.

**D4**

> Reuse fgos_process::path::plain_path after canonicalize; fgos_git's realpath_or_self is pub(crate).

## Hand-off

**Outcome (the item as written)**

> The scratch-root timer guard compares a resolved project root with unresolved scratch roots, so it never fires on macOS or under a symlinked TMPDIR
> 
> 
> # Why
> 
> packages/distribution/rust/src/timer.rs is_scratch_project compares the project root, which arrives resolved (packages/git/rust/src/invocation_root.rs realpath_or_self), against /tmp, /var/tmp and $TMPDIR as given. On macOS /tmp is /private/tmp and $TMPDIR resolves under /private/var/folders, so a bench project in /tmp still gets a launchd timer; the same holds on Linux when $TMPDIR is a symlink. A timer installed before the guard existed for a project that still exists is also never reported or removed (the guard returns Plan::Skip, as the older state-root skip does). Host::system's default list has no test, and a TMPDIR of / would make every project outside $HOME a scratch project. Found in review of plan 261208-1813-release-land-no-false-fail (landed dc89a3fa04); its criterion 5 is debt-ok.
> 
> # Done when
> 
> Scratch roots and home are resolved (canonicalize, falling back to the raw path) before comparison; a test with a symlinked scratch root shows no timer is planned; TMPDIR of / is ignored; the default list built by Host::system is asserted.
> 
> # Notes
> 
> Review dispositions are in plans/261208-1813-release-land-no-false-fail/reports/closing.md.

**Verify command**

> cargo test -p fgos-distribution timer

**Evidence**

> packages/distribution/rust/src/timer.rs:513-519 - is_scratch_project uses Path::starts_with on the given paths, with no resolution
> packages/distribution/rust/src/timer.rs:504-508 - Host::system takes /tmp, /var/tmp and any non-empty $TMPDIR as given, including /
> packages/git/rust/src/invocation_root.rs:342-346 - realpath_or_self canonicalizes, falls back to the raw path, and is pub(crate)
> packages/process/rust/src/path.rs:8 - plain_path is public, and fgos-distribution already depends on fgos-process (packages/distribution/rust/Cargo.toml:15)
> packages/distribution/rust/src/timer.rs:1008-1014 - the guard returns Plan::Skip, so an already installed timer is not removed
> packages/distribution/rust/src/timer.rs:875 - the only caller of Host::system; lines 1467 and 2171 set scratch_roots by hand, so the default list is untested
> packages/distribution/rust/src/timer.rs:2167-2185 - the existing test uses a /var/tmp project path that need not exist, so it falls back raw while an existing root resolves (macOS /private/var/tmp)
> plans/261208-1813-release-land-no-false-fail/reports/closing.md - review dispositions 1-3 defer these points to this row
> docs/platform/packaging-distribution/spec.md:183 - states the scratch-folder rule

Source: p-wpobsx44rc

discussion: settled
