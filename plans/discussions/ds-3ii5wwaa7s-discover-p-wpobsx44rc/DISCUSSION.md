---
id: ds-3ii5wwaa7s
title: "Discovery: The scratch-root timer guard compares a resolved project root with unresolved scratch roots, so it never fires on macOS or under a symlinked TMPDIR"
status: settled
source:
  - p-wpobsx44rc
created: 2026-12-24
case: wf-run-1798108323875-68daf13e
---

# Discovery: The scratch-root timer guard compares a resolved project root with unresolved scratch roots, so it never fires on macOS or under a symlinked TMPDIR

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The defect is confirmed in the source. Host::system keeps /tmp, /var/tmp and $TMPDIR as given, and is_scratch_project compares them with the project root by path prefix. All four Done-when points are local to timer.rs.

## 4. Quyết định đã chốt

**D1**

> Resolve project_root inside the comparison too, not only the scratch roots and home: a --dir root is only lexically resolved (invocation_root.rs:162-177), so resolving one side alone would stop /tmp matching such a root on macOS.

**D2**

> Use canonicalize with a fallback to the raw path, and drop any scratch root that resolves to the filesystem root.

**D3**

> Keep the rule that a project under home is never scratch, compared on resolved paths.

**D4**

> Reporting or removing a timer installed before the guard is outside Done-when; record it as separate work so closing this row does not drop it.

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

> cargo test -p fgos-distribution --lib timer::

**Evidence**

> packages/distribution/rust/src/timer.rs:504-508 - default scratch roots are /tmp, /var/tmp and a non-empty TMPDIR, stored unresolved
> packages/distribution/rust/src/timer.rs:512-519 - is_scratch_project uses starts_with on project_root, home and the roots as given
> packages/distribution/rust/src/timer.rs:1009 - the only production use of is_scratch_project, inside plan()
> packages/distribution/rust/src/timer.rs:486 - Host::system takes a lookup closure, so the default list can be asserted without setting process env
> packages/distribution/rust/src/timer.rs:2163-2192 - the existing scratch test sets scratch_roots by hand; this is the proof to extend
> packages/git/rust/src/invocation_root.rs:342-346 - realpath_or_self canonicalizes the project root on the caller-tree path
> packages/git/rust/src/invocation_root.rs:162-177 - a --dir root is returned after lexical resolve only

Source: p-wpobsx44rc

discussion: settled
