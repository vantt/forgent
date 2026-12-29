//! Explicit non-event transfers. Remote transport is never enabled by another port.
use crate::{
    driver::{Output, Policy},
    ref_family_of,
    refs::{direct, pending, receipt, sync_refs, tip, zero_oid, Authority},
    wal::{self, Begin, Intent, OperationKind, Outcome, Phase, Tip, Wal},
    RefFamily, *,
};
use fgos_holder_lock::{BorrowedHandle, LockScope};
use serde::Serialize;
use std::time::Duration;

/// An exact expected-tip lease on the one destination of a push.
#[derive(Clone, Copy)]
enum Lease<'a> {
    /// Compare-and-delete of a claim ref.
    Delete(&'a Oid),
    /// Force-with-lease of a branch update.
    Update(&'a Oid),
    /// Force-with-lease of a ref of a family its owner resets; none means the ref must still be absent.
    Replace(Option<&'a Oid>),
}
#[derive(Debug, Clone, Serialize)]
pub struct RefMapping {
    pub source: RefName,
    pub destination: RefName,
}
/// The one push a Land session may make from inside its own chain: a branch holding its
/// candidate commit to its own destination. The binding is the Land chain's, so admission
/// exempts only that chain. The transfer sends exactly `candidate`: a source branch that no
/// longer resolves to it refuses before anything is journalled or sent.
pub(crate) struct LandPush {
    pub binding: String,
    pub source: RefName,
    pub destination: RefName,
    pub candidate: Oid,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteRef {
    pub name: RefName,
    pub oid: Oid,
}
/// The transport policy every remote call carries: one protocol allowed, no
/// prompts, no credentials helper.
pub(crate) fn transfer_argv(scheme: &str, args: &[String]) -> Vec<String> {
    let mut argv: Vec<String> = [
        "-c",
        "protocol.allow=never",
        "-c",
        &format!("protocol.{scheme}.allow=always"),
        "-c",
        "core.sshCommand=ssh -oBatchMode=yes",
        "-c",
        "core.askPass=",
    ]
    .map(str::to_owned)
    .to_vec();
    argv.extend_from_slice(args);
    argv
}
/// One `ls-remote` line: the object id and the ref name.
fn advertisement_line(line: &str) -> Result<(&str, &str)> {
    line.split_once('\t')
        .ok_or_else(|| failure("invalid-remote-advertisement"))
}
impl GitDriver {
    /// The one remote door: read the configured URL raw, refuse what must
    /// never reach git, compare it with the grant's pin and name its
    /// transport. Callers run the transfer under their own authority.
    pub(crate) fn remote_target(
        &self,
        repo: &RepoHandle,
        grant: &RemoteGrant,
    ) -> Result<(String, &'static str)> {
        if !wal::valid_id(&grant.name) {
            return Err(failure("remote-not-granted"));
        }
        let out = self.checked(
            repo,
            &["remote", "get-url", "--", &grant.name],
            Policy::Inspect,
        )?;
        let url = std::str::from_utf8(out.strip_suffix(b"\n").unwrap_or(&out))
            .map_err(|_| failure("git-protocol-invalid-utf8"))?;
        // Every URL accepted here reads back identically in display form, so the pin is a raw compare.
        if url != grant.pinned_url || url_has_credentials_or_controls(url) || url.starts_with('-') {
            return Err(failure("remote-url-not-pinned-or-credentials-present"));
        }
        let scheme = if url.starts_with('/') || url.starts_with("file://") || is_drive_path(url) {
            "file"
        } else if url.starts_with("https://") {
            "https"
        } else if url.starts_with("ssh://") || is_scp_form(url) {
            "ssh"
        } else {
            return Err(failure("remote-protocol-not-supported"));
        };
        Ok((url.to_owned(), scheme))
    }
    fn transfer_call(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        scheme: &str,
        args: &[String],
    ) -> Result<Output> {
        scope.validate().map_err(failure)?;
        self.preflight(repo)?;
        let argv = transfer_argv(scheme, args);
        let held = scope.holding().map_err(failure)?;
        let loan = held.last().and_then(|h| scope.handle(&h.name));
        self.invoke(
            Some(repo),
            repo.trusted_main_root(),
            &argv.iter().map(String::as_str).collect::<Vec<_>>(),
            Policy::Remote,
            loan.map(|h| h as &dyn crate::driver::BorrowedSpawn),
            true,
            16 * 1024 * 1024,
            self.transfer_timeout(),
        )
    }
    fn remote_scope<'a>(&self, held: Vec<BorrowedHandle<'a>>) -> Result<LockScope<'a>> {
        let scope = LockScope::seeded(held).map_err(failure)?;
        if scope
            .holding()
            .map_err(failure)?
            .iter()
            .any(|h| h.rank >= 60)
        {
            return Err(failure("lock-order-violation"));
        }
        Ok(scope)
    }
    fn advertised(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        url: &str,
        scheme: &str,
        names: &[RefName],
    ) -> Result<Vec<RemoteRef>> {
        if names.is_empty()
            || names.len() > 256
            || names.iter().any(|n| {
                n.as_str().starts_with("refs/fgos/") && self.remote_family(n.as_str()).is_none()
            })
        {
            return Err(failure("invalid-explicit-remote-refs"));
        }
        let patterns: Vec<&str> = names.iter().map(RefName::as_str).collect();
        let out = self.ls_remote(repo, scope, url, scheme, &[], &patterns)?;
        let mut result = vec![];
        for line in std::str::from_utf8(&out).map_err(failure)?.lines() {
            let (oid, name) = advertisement_line(line)?;
            let name = RefName::parse(name).map_err(failure)?;
            if !names.contains(&name) {
                return Err(failure("unexpected-remote-ref"));
            }
            result.push(RemoteRef {
                name,
                oid: Oid::parse(oid, repo.object_format()).map_err(failure)?,
            });
        }
        Ok(result)
    }
    /// The one `ls-remote` call: `flags` go before the URL, `patterns` after it.
    fn ls_remote(
        &self,
        repo: &RepoHandle,
        scope: &LockScope<'_>,
        url: &str,
        scheme: &str,
        flags: &[&str],
        patterns: &[&str],
    ) -> Result<Vec<u8>> {
        let mut args: Vec<String> = vec!["ls-remote".into(), "--refs".into()];
        args.extend(flags.iter().map(|f| (*f).into()));
        args.extend(["--".into(), url.into()]);
        args.extend(patterns.iter().map(|p| (*p).into()));
        let out = self.transfer_call(repo, scope, scheme, &args)?;
        if !out.success {
            return Err(out.error("remote-advertisement-failed"));
        }
        Ok(out.stdout)
    }
    /// The names the remote holds under `family`, a listing only: nothing is fetched or written.
    pub fn list_remote_family(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        grant: &RemoteGrant,
        family: &RefFamily,
    ) -> Result<Vec<RefName>> {
        let listed = self.list_remote_families(repo, held, grant, &[family])?;
        Ok(listed.into_iter().map(|r| r.name).collect())
    }
    /// Every ref the remote holds under any of `families`, with its tip, in one remote call.
    pub fn list_remote_families(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        grant: &RemoteGrant,
        families: &[&RefFamily],
    ) -> Result<Vec<RemoteRef>> {
        if families.is_empty()
            || families
                .iter()
                .any(|f| !f.remote || !f.prefix.ends_with('/'))
        {
            return Err(failure("invalid-remote-mappings"));
        }
        let scope = self.remote_scope(held)?;
        let (url, scheme) = self.remote_target(repo, grant)?;
        let patterns: Vec<String> = families.iter().map(|f| format!("{}*", f.prefix)).collect();
        let patterns: Vec<&str> = patterns.iter().map(String::as_str).collect();
        let out = self.ls_remote(repo, &scope, &url, scheme, &[], &patterns)?;
        let mut listed = vec![];
        for line in std::str::from_utf8(&out).map_err(failure)?.lines() {
            let (oid, name) = advertisement_line(line)?;
            if families.iter().any(|f| f.holds(name)) {
                listed.push(RemoteRef {
                    name: RefName::parse(name).map_err(failure)?,
                    oid: Oid::parse(oid, repo.object_format()).map_err(failure)?,
                });
            }
        }
        Ok(listed)
    }
    /// Downloads the objects of the remote's `names`, all in one fetch that writes no ref, no `FETCH_HEAD` and no
    /// journal chain. `false` when git could not fetch them all, as when one of the names is gone.
    pub fn fetch_objects(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        grant: &RemoteGrant,
        names: &[RefName],
    ) -> Result<bool> {
        if names.is_empty()
            || names.len() > 4096
            || names
                .iter()
                .any(|n| self.remote_family(n.as_str()).is_none())
        {
            return Err(failure("invalid-explicit-remote-refs"));
        }
        let scope = self.remote_scope(held)?;
        let (url, scheme) = self.remote_target(repo, grant)?;
        let mut args: Vec<String> = [
            "fetch",
            "--no-write-fetch-head",
            "--no-tags",
            "--no-recurse-submodules",
            "--no-auto-maintenance",
            "--",
        ]
        .map(str::to_owned)
        .to_vec();
        args.push(url);
        args.extend(names.iter().map(|n| n.as_str().to_owned()));
        Ok(self.transfer_call(repo, &scope, scheme, &args)?.success)
    }
    /// Every branch the remote holds (`refs/heads/`), with its tip. Read-only. A branch whose name [`RefName`] cannot
    /// parse is left out, so one oddly named branch does not fail the whole list.
    pub fn list_remote_branches(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        grant: &RemoteGrant,
    ) -> Result<Vec<RemoteRef>> {
        let scope = self.remote_scope(held)?;
        let (url, scheme) = self.remote_target(repo, grant)?;
        let out = self.ls_remote(repo, &scope, &url, scheme, &["--heads"], &[])?;
        let mut result = vec![];
        for line in out.split(|b| *b == b'\n').filter(|l| !l.is_empty()) {
            let Ok(line) = std::str::from_utf8(line) else {
                continue;
            };
            let (oid, name) = advertisement_line(line)?;
            let Ok(name) = RefName::parse(name) else {
                continue;
            };
            result.push(RemoteRef {
                name,
                oid: Oid::parse(oid, repo.object_format()).map_err(failure)?,
            });
        }
        Ok(result)
    }
    pub fn inspect_remote(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        grant: &RemoteGrant,
        names: &[RefName],
    ) -> Result<Vec<RemoteRef>> {
        let scope = self.remote_scope(held)?;
        let (url, scheme) = self.remote_target(repo, grant)?;
        self.advertised(repo, &scope, &url, scheme, names)
    }
    pub fn fetch_refs(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        grant: &RemoteGrant,
        mappings: &[RefMapping],
        writer: &str,
        id: &str,
    ) -> Result<Receipt> {
        self.transfer_refs(
            repo,
            held,
            grant,
            mappings,
            writer,
            id,
            false,
            &wal::OsFileSystem,
        )
    }
    pub fn push_refs(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        grant: &RemoteGrant,
        mappings: &[RefMapping],
        writer: &str,
        id: &str,
    ) -> Result<Receipt> {
        self.transfer_refs(
            repo,
            held,
            grant,
            mappings,
            writer,
            id,
            true,
            &wal::OsFileSystem,
        )
    }
    /// The handed family of `name` this port may carry.
    fn remote_family(&self, name: &str) -> Option<&'static RefFamily> {
        ref_family_of(self.ref_families(), name).filter(|family| family.remote)
    }
    /// Mirrors every ref of `family` the remote advertises. `Ok(false)` when a mirror could not be installed because
    /// it moved while the objects were fetched; asking again settles it.
    #[allow(clippy::too_many_arguments)]
    pub fn fetch_family(
        &self,
        repo: &RepoHandle,
        grant: &RemoteGrant,
        family: &RefFamily,
        writer: &str,
        id: &str,
    ) -> Result<bool> {
        if !family.remote || !family.prefix.ends_with('/') {
            return Err(failure("invalid-remote-mappings"));
        }
        let (url, scheme) = self.remote_target(repo, grant)?;
        let scope = self.remote_scope(vec![])?;
        let pattern = format!("{}*", family.prefix);
        let out = self.ls_remote(repo, &scope, &url, scheme, &[], &[&pattern])?;
        let mut mappings = vec![];
        for line in std::str::from_utf8(&out).map_err(failure)?.lines() {
            let (_, name) = advertisement_line(line)?;
            if !family.holds(name) {
                continue;
            }
            let destination = crate::families::mirror_of(&grant.name, name)
                .ok_or_else(|| failure("invalid-mirror-ref"))?;
            mappings.push(RefMapping {
                source: RefName::parse(name).map_err(failure)?,
                destination: RefName::parse(&destination).map_err(failure)?,
            });
        }
        // Each chunk's recorded operation stays well inside one journal record.
        for (chunk, mappings) in mappings.chunks(128).enumerate() {
            let receipt = self.fetch_refs(
                repo,
                vec![],
                grant,
                mappings,
                writer,
                &format!("{id}-{chunk}"),
            )?;
            if !matches!(receipt.remote, Remote::Acknowledged) {
                return Ok(false);
            }
        }
        Ok(true)
    }
    /// Pushes `reference` over the remote's ref of a family its owner resets, only while the remote still holds
    /// `expected`, or nothing when `expected` is none. The finished chain is compacted at once, so it never stands in
    /// the way of a later publication of the ref.
    #[allow(clippy::too_many_arguments)]
    pub fn push_replacing(
        &self,
        repo: &RepoHandle,
        grant: &RemoteGrant,
        reference: &RefName,
        expected: Option<&Oid>,
        writer: &str,
        id: &str,
    ) -> Result<Receipt> {
        if !self
            .remote_family(reference.as_str())
            .is_some_and(|family| family.remote_replace)
        {
            return Err(failure("invalid-remote-mappings"));
        }
        let receipt = self.transfer_refs_inner(
            repo,
            vec![],
            grant,
            &[RefMapping {
                source: reference.clone(),
                destination: reference.clone(),
            }],
            writer,
            id,
            true,
            &wal::OsFileSystem,
            None,
            Some(Lease::Replace(expected)),
        )?;
        // A compaction that cannot finish is left to housekeeping; an unknown outcome keeps its evidence.
        let reader = crate::driver::WalReader { driver: self, repo };
        let _ = Wal::open(repo)?.compact_finished(
            &reader,
            &|chain| chain.last().operation_id != id,
            &wal::PassBound::UNBOUNDED,
        );
        Ok(receipt)
    }
    /// Deletes one ref of a family that may be deleted remotely, under a lease: it must still hold the tip the caller
    /// checked.
    #[allow(clippy::too_many_arguments)]
    pub fn delete_leased_ref(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        grant: &RemoteGrant,
        reference: &RefName,
        expected: &Oid,
        writer: &str,
        id: &str,
    ) -> Result<Receipt> {
        if !self
            .remote_family(reference.as_str())
            .is_some_and(|family| family.remote_delete)
        {
            return Err(failure("invalid-remote-mappings"));
        }
        self.transfer_refs_inner(
            repo,
            held,
            grant,
            &[RefMapping {
                source: reference.clone(),
                destination: reference.clone(),
            }],
            writer,
            id,
            true,
            &wal::OsFileSystem,
            None,
            Some(Lease::Delete(expected)),
        )
    }
    /// Push one ordinary branch with an exact expected-tip lease (force-with-lease): the update lands even when it is
    /// not a fast-forward, but only while the remote branch still sits on `expected`, the tip the caller last saw.
    /// One transfer chain, journalled as every push is.
    #[allow(clippy::too_many_arguments)]
    pub fn push_branch_with_lease(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        grant: &RemoteGrant,
        mapping: &RefMapping,
        expected: &Oid,
        writer: &str,
        id: &str,
    ) -> Result<Receipt> {
        self.transfer_refs_inner(
            repo,
            held,
            grant,
            std::slice::from_ref(mapping),
            writer,
            id,
            true,
            &wal::OsFileSystem,
            None,
            Some(Lease::Update(expected)),
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn transfer_refs<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        grant: &RemoteGrant,
        mappings: &[RefMapping],
        writer: &str,
        id: &str,
        push: bool,
        filesystem: &F,
    ) -> Result<Receipt> {
        self.transfer_refs_with(
            repo, held, grant, mappings, writer, id, push, filesystem, None,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn transfer_refs_with<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        grant: &RemoteGrant,
        mappings: &[RefMapping],
        writer: &str,
        id: &str,
        push: bool,
        filesystem: &F,
        land: Option<&LandPush>,
    ) -> Result<Receipt> {
        self.transfer_refs_inner(
            repo, held, grant, mappings, writer, id, push, filesystem, land, None,
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn transfer_refs_inner<F: wal::FileSystem>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        grant: &RemoteGrant,
        mappings: &[RefMapping],
        writer: &str,
        id: &str,
        push: bool,
        filesystem: &F,
        land: Option<&LandPush>,
        lease: Option<Lease<'_>>,
    ) -> Result<Receipt> {
        let deleting = matches!(lease, Some(Lease::Delete(_)));
        let scope = self.remote_scope(held)?;
        if writer.is_empty() || mappings.is_empty() || mappings.len() > 256 {
            return Err(failure("invalid-remote-mappings"));
        }
        let mut destinations = std::collections::BTreeSet::new();
        for m in mappings {
            let claim = self.remote_family(m.source.as_str()).is_some()
                && if push {
                    m.source == m.destination
                } else {
                    m.destination.as_str()
                        == format!(
                            "refs/fgos/remotes/{}/{}",
                            grant.name,
                            &m.source.as_str()["refs/fgos/".len()..]
                        )
                };
            let ordinary = !m.source.as_str().starts_with("refs/fgos/")
                && !m.destination.as_str().starts_with("refs/fgos/")
                && if push {
                    m.destination.as_str().starts_with("refs/heads/")
                } else {
                    m.destination.as_str().starts_with("refs/remotes/")
                };
            if (!claim && !ordinary)
                || (deleting
                    && (!push
                        || !self
                            .remote_family(m.source.as_str())
                            .is_some_and(|family| family.remote_delete)))
                || !destinations.insert(m.destination.as_str())
            {
                return Err(failure("invalid-remote-mappings"));
            }
        }
        let (url, scheme) = self.remote_target(repo, grant)?;
        let wal = Wal::open_with(repo, filesystem)?;
        let resources: Vec<String> = destinations.into_iter().map(str::to_owned).collect();
        // The request is valid, so a dead writer's chain on its destinations is settled now, lending the caller's
        // locks (the recovery takes worktree-admin itself).
        let lent = scope
            .holding()
            .map_err(failure)?
            .iter()
            .filter_map(|h| scope.handle(&h.name))
            .map(BorrowedHandle::new)
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|e| failure(format!("{e:?}")))?;
        let settled = crate::refs::settle_dead_writer_chains(
            &crate::refs::Settle {
                driver: self,
                repo,
                held: &lent,
                writer,
            },
            &wal,
            id,
            &resources,
        );
        match land {
            Some(l) => {
                if !push
                    || mappings.len() != 1
                    || mappings[0].source != l.source
                    || mappings[0].destination != l.destination
                {
                    return Err(failure("invalid-remote-mappings"));
                }
                settled.admit_land(&wal, id, &resources, &l.binding, self, repo)?
            }
            None => settled.admit(&wal, id, &resources)?,
        }
        let digest = if let Some(lease) = lease {
            let (kind, oid) = match lease {
                Lease::Delete(oid) => ("delete-claim", Some(oid)),
                Lease::Update(oid) => ("update-lease", Some(oid)),
                Lease::Replace(oid) => ("replace-lease", oid),
            };
            wal::canonical_digest(&(push, &url, mappings, writer, kind, oid))?
        } else {
            wal::canonical_digest(&(push, &url, mappings, writer))?
        };
        // Terminal replay returns its recorded acknowledgement, without a new
        // network request. A pending id can never send a second transfer.
        match wal.inspect(id) {
            Ok(c) => {
                if c.intent().request_digest != digest {
                    return Err(failure("operation-id-conflict"));
                }
                return match c.outcome() {
                    Some(Outcome::Transfer {
                        acknowledged,
                        unknown,
                        ..
                    }) => receipt(
                        id,
                        c.intent(),
                        ExpectedTip::Absent,
                        false,
                        Checkout::NotApplicable,
                        if *acknowledged {
                            Remote::Acknowledged
                        } else if *unknown {
                            Remote::Unknown
                        } else {
                            Remote::Rejected
                        },
                    ),
                    _ => Err(recovery("operation-recovery-required")),
                };
            }
            Err(wal::WalError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(recovery(format!("git-wal-unreadable: {e}"))),
        }
        let refspecs: Vec<String> = mappings
            .iter()
            .map(|m| {
                format!(
                    "{}:{}",
                    if deleting { "" } else { m.source.as_str() },
                    m.destination.as_str()
                )
            })
            .collect();
        let authority_binding =
            wal::canonical_digest(&(wal.repository_identity(), "remote", &grant.name, &url))?;
        let intent_for = |targets: Vec<(String, Tip, Tip)>| {
            let (url, refspecs) = (url.clone(), refspecs.clone());
            Intent {
                kind: if push {
                    OperationKind::RemotePush {
                        url,
                        refspecs,
                        targets,
                    }
                } else {
                    OperationKind::RemoteFetch {
                        url,
                        refspecs,
                        targets,
                    }
                },
                request_digest: digest.clone(),
                repo_identity: wal.repository_identity().into(),
                resource_set: resources.clone(),
                authority_binding: authority_binding.clone(),
                writer_identity: writer.into(),
                object_format: repo.object_format(),
                expected: Tip::Absent,
                next: Tip::Absent,
            }
        };
        // A compacted transfer answers from its ledger entry before any network call: the binding it recorded
        // does not depend on the advertised targets.
        if let Some(c) = wal.compacted(id)? {
            let probe = intent_for(vec![]);
            if !c.matches(&probe)? {
                return Err(failure("operation-id-conflict"));
            }
            return compacted_transfer_receipt(id, &probe, &c);
        }
        // Advertisement is read-only. Bind exact old/new targets in Intent.
        let names: Vec<_> = mappings
            .iter()
            .map(|m| {
                if push {
                    m.destination.clone()
                } else {
                    m.source.clone()
                }
            })
            .collect();
        let advertised = self.advertised(repo, &scope, &url, scheme, &names)?;
        let mut updates = vec![];
        for m in mappings {
            let remote = advertised
                .iter()
                .find(|r| {
                    r.name
                        == if push {
                            m.destination.clone()
                        } else {
                            m.source.clone()
                        }
                })
                .map(|r| ExpectedTip::Oid(r.oid.clone()))
                .unwrap_or(ExpectedTip::Absent);
            let local = if deleting {
                ExpectedTip::Absent
            } else {
                direct(self, repo, if push { &m.source } else { &m.destination })?
            };
            let (old, next) = if push {
                (
                    match lease {
                        Some(Lease::Delete(oid)) => ExpectedTip::Oid(oid.clone()),
                        _ => remote,
                    },
                    local,
                )
            } else {
                (local, remote)
            };
            if next == ExpectedTip::Absent && !deleting {
                return Err(failure("remote-source-absent"));
            }
            // The push names the commit by this OID, so it is the commit sent.
            if land.is_some_and(|l| ExpectedTip::Oid(l.candidate.clone()) != next) {
                return Err(failure("land-push-source-moved"));
            }
            if push {
                if let ExpectedTip::Oid(oid) = &next {
                    self.checked(
                        repo,
                        &["cat-file", "-e", &format!("{}^{{commit}}", oid.as_str())],
                        Policy::Inspect,
                    )?;
                }
            }
            updates.push((&m.destination, old, next));
        }
        let targets = updates
            .iter()
            .map(|(n, o, v)| (n.as_str().into(), tip(o), tip(v)))
            .collect();
        let intent = intent_for(targets);
        let authority = Authority {
            scope: &scope,
            binding: intent.authority_binding.clone(),
        };
        let chain = match wal.begin(id, intent, &authority)? {
            Begin::Created(c) => c,
            Begin::Existing(c) => {
                return match c.outcome() {
                    Some(Outcome::Transfer {
                        acknowledged,
                        unknown,
                        ..
                    }) => receipt(
                        id,
                        c.intent(),
                        ExpectedTip::Absent,
                        false,
                        Checkout::NotApplicable,
                        if *acknowledged {
                            Remote::Acknowledged
                        } else if *unknown {
                            Remote::Unknown
                        } else {
                            Remote::Rejected
                        },
                    ),
                    _ => Err(recovery("operation-recovery-required")),
                };
            }
            Begin::Compacted(c) => return compacted_transfer_receipt(id, &intent_for(vec![]), &c),
        };
        let chain = wal.append(&chain, Phase::Prepared)?;
        scope.validate().map_err(failure)?;
        let attempted = wal.append(
            &chain,
            Phase::TargetAttempt {
                prior_target_attempt: None,
                expected: Tip::Absent,
                next: Tip::Absent,
            },
        )?;
        let mut install_attempted = false;
        let result = (|| {
            filesystem
                .checkpoint("before-remote-transfer")
                .map_err(failure)?;
            let mut args: Vec<String> = if push {
                vec![
                    "push",
                    "--atomic",
                    "--porcelain",
                    "--no-verify",
                    "--no-follow-tags",
                    "--recurse-submodules=no",
                ]
            } else {
                durable_args(&[
                    "fetch",
                    "--no-write-fetch-head",
                    "--no-tags",
                    "--no-recurse-submodules",
                    "--no-auto-maintenance",
                    "--",
                ])
            }
            .into_iter()
            .map(str::to_owned)
            .collect();
            if let Some(lease) = lease {
                // An exact lease is compare-and-swap, not permission to overwrite a moved ref. An empty value means
                // the ref must still be absent.
                let held = match lease {
                    Lease::Delete(oid) | Lease::Update(oid) => oid.as_str(),
                    Lease::Replace(oid) => oid.map_or("", Oid::as_str),
                };
                args.push(format!(
                    "--force-with-lease={}:{held}",
                    mappings[0].destination.as_str()
                ));
            }
            if push {
                args.push("--".into());
            }
            args.push(url.clone());
            args.extend(updates.iter().map(|(dest, _, oid)| {
                let source = match oid {
                    ExpectedTip::Oid(oid) => oid.as_str(),
                    ExpectedTip::Absent => "",
                };
                if push {
                    format!("{}:{}", source, dest.as_str())
                } else {
                    source.into()
                }
            }));
            let out = self.transfer_call(repo, &scope, scheme, &args)?;
            filesystem
                .checkpoint("after-remote-transfer")
                .map_err(failure)?;
            let mut observations = vec![];
            let mut acknowledged = out.success;
            let mut installed = 0;
            if push {
                let actual = self.advertised(
                    repo,
                    &scope,
                    &url,
                    scheme,
                    &mappings
                        .iter()
                        .map(|m| m.destination.clone())
                        .collect::<Vec<_>>(),
                )?;
                for (name, _, next) in &updates {
                    let observed = actual
                        .iter()
                        .find(|r| r.name == **name)
                        .map(|r| ExpectedTip::Oid(r.oid.clone()))
                        .unwrap_or(ExpectedTip::Absent);
                    acknowledged &= observed == *next;
                    observations.push((name.as_str().into(), tip(&observed)));
                }
            } else if out.success {
                sync_downloaded_objects(repo)?;
                // Fetch objects only. Install remote-tracking destinations using
                // exact-old no-dereference CAS, never Git fetch's blind mapping.
                let mut stale = false;
                for (name, old, _) in &updates {
                    stale |= direct(self, repo, name)? != *old;
                }
                for (name, old, next) in &updates {
                    let ExpectedTip::Oid(next) = next else {
                        return Err(failure("remote-source-absent"));
                    };
                    scope.validate().map_err(failure)?;
                    if stale {
                        acknowledged = false;
                        observations.push((name.as_str().into(), tip(&direct(self, repo, name)?)));
                        continue;
                    }
                    let zero = zero_oid(repo.object_format());
                    let prior = old.clone();
                    let old = match old {
                        ExpectedTip::Oid(o) => o.as_str(),
                        _ => zero.as_str(),
                    };
                    self.preflight(repo)?;
                    let held = scope.holding().map_err(failure)?;
                    let loan = held.last().and_then(|h| scope.handle(&h.name));
                    install_attempted = true;
                    let cas = self.invoke(
                        Some(repo),
                        repo.trusted_main_root(),
                        &durable_args(&[
                            "update-ref",
                            "--no-deref",
                            name.as_str(),
                            next.as_str(),
                            old,
                        ]),
                        if loan.is_some() {
                            Policy::Publication
                        } else {
                            Policy::LocalMutation
                        },
                        loan.map(|h| h as &dyn crate::driver::BorrowedSpawn),
                        true,
                        1024 * 1024,
                        Duration::from_secs(30),
                    )?;
                    let observed = direct(self, repo, name)?;
                    if !cas.success || observed != ExpectedTip::Oid(next.clone()) {
                        acknowledged = false;
                    }
                    if cas.success
                        && observed == ExpectedTip::Oid(next.clone())
                        && observed != prior
                    {
                        installed += 1;
                    }
                    sync_refs(repo, name)?;
                    observations.push((name.as_str().into(), tip(&observed)));
                }
            }
            if !push && !out.success {
                for (name, _, _) in &updates {
                    observations.push((name.as_str().into(), tip(&direct(self, repo, name)?)));
                }
            }
            // All unchanged targets establish rejection. Partial/mismatched
            // observations cannot establish an atomic remote outcome.
            let unchanged = updates.iter().all(|(name, old, _)| {
                observations
                    .iter()
                    .any(|(n, value)| n == name.as_str() && *value == tip(old))
            });
            // A concurrent winner may have changed the advertised tip while this push was rejected. Git's
            // per-ref porcelain rejection proves this transfer sent nothing, even when old != observed.
            let rejected = push
                && !out.success
                && mappings.iter().all(|m| {
                    std::str::from_utf8(&out.stdout)
                        .unwrap_or_default()
                        .lines()
                        .any(|line| {
                            line.starts_with("!\t")
                                && line.split('\t').nth(1).is_some_and(|spec| {
                                    spec.ends_with(&format!(":{}", m.destination.as_str()))
                                })
                        })
                });
            let unknown = !acknowledged
                && if push {
                    !unchanged && !rejected
                } else {
                    installed > 0
                };
            wal.append(
                &attempted,
                Phase::Outcome(Outcome::Transfer {
                    acknowledged,
                    unknown,
                    observations,
                    details: vec![if acknowledged {
                        "acknowledged"
                    } else if unknown {
                        "remote-outcome-unknown"
                    } else {
                        "rejected"
                    }
                    .into()],
                }),
            )?;
            receipt(
                id,
                attempted.intent(),
                ExpectedTip::Absent,
                false,
                Checkout::NotApplicable,
                if acknowledged {
                    Remote::Acknowledged
                } else if unknown {
                    Remote::Unknown
                } else {
                    Remote::Rejected
                },
            )
        })();
        if !push && !install_attempted {
            if let Err(error) = &result {
                let observations: Result<Vec<_>> = updates
                    .iter()
                    .map(|(name, _, _)| Ok((name.as_str().into(), tip(&direct(self, repo, name)?))))
                    .collect();
                if let Ok(observations) = observations {
                    if wal
                        .append(
                            &attempted,
                            Phase::Outcome(Outcome::Transfer {
                                acknowledged: false,
                                unknown: false,
                                observations,
                                details: vec![error.cause.clone()],
                            }),
                        )
                        .is_ok()
                    {
                        return receipt(
                            id,
                            attempted.intent(),
                            ExpectedTip::Absent,
                            false,
                            Checkout::NotApplicable,
                            Remote::Rejected,
                        );
                    }
                }
            }
        }
        result.map_err(|e| {
            let mut e = pending(e, id);
            if push {
                e.code = ResultCode::RemoteOutcomeUnknown;
                e.cause = "remote-outcome-unknown".into();
            }
            e
        })
    }
}

// Git syncs object bytes with core.fsync=all; persist pack/fanout names before
// installing fetched refs. Refuse links instead of following an object escape.
// Every object directory is synced, whatever the fetch wrote: plain Git commands write here without
// syncing, and this is what makes their names durable. The syncs of one batch run together, so the
// filesystem can serve them with few commits.
fn sync_downloaded_objects(repo: &RepoHandle) -> Result<()> {
    let objects = repo.common_dir().join("objects");
    let mut dirs = Vec::new();
    for entry in std::fs::read_dir(&objects).map_err(failure)? {
        let entry = entry.map_err(failure)?;
        let meta = entry.file_type().map_err(failure)?;
        if meta.is_symlink() {
            return Err(failure("untrusted-object-directory"));
        }
        if meta.is_dir() {
            dirs.push(entry.path());
        }
    }
    for batch in dirs.chunks(32) {
        let batch: Vec<&std::path::Path> = batch.iter().map(std::path::PathBuf::as_path).collect();
        fgos_durable_file::sync_directories(&batch).map_err(failure)?;
    }
    fgos_durable_file::sync_directory(&objects).map_err(failure)
}

// SSH user names select an account, not a password. Other userinfo and all
// password-bearing SSH userinfo are credentials; so is anything that could
// pass for an option, a git transport helper or more than one argument.
pub(crate) fn userinfo_is_credential(scheme: &str, user: &str) -> bool {
    scheme != "ssh" || user.is_empty() || user.starts_with('-') || user.contains([':', '%', '@'])
}

pub(crate) fn url_has_credentials_or_controls(url: &str) -> bool {
    if url
        .bytes()
        .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
        || url.contains(['?', '#'])
        || url.contains("::")
    {
        return true;
    }
    let Some((scheme, rest)) = url.split_once("://") else {
        return false;
    };
    let authority = rest.split('/').next().unwrap_or("");
    match authority.rsplit_once('@') {
        None => scheme == "ssh" && authority.starts_with('-'),
        Some((user, host)) => {
            userinfo_is_credential(scheme, user) || (scheme == "ssh" && host.starts_with('-'))
        }
    }
}

/// git's scp form `[user@]host:path`: no scheme, the first `:` before any `/`,
/// a plain host name and an account name. `user:secret@host:path` also reads as
/// host `user` with a path, so an `@` in the path's first segment is refused.
/// `C:\dir` or `C:/dir`: a local path on Windows, never an scp-style host.
fn is_drive_path(url: &str) -> bool {
    let bytes = url.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/')
}

fn is_scp_form(url: &str) -> bool {
    let Some((target, path)) = url.split_once(':') else {
        return false;
    };
    if url.contains("://")
        || target.contains('/')
        || path.split('/').next().unwrap_or("").contains('@')
    {
        return false;
    }
    let (user, host) = match target.rsplit_once('@') {
        Some((user, host)) => (Some(user), host),
        None => (None, target),
    };
    let host_ok = !host.is_empty()
        && !host.starts_with('-')
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b));
    host_ok && !user.is_some_and(|u| userinfo_is_credential("ssh", u))
}

impl GitDriver {
    /// A transport timeout stays unknown: observation never repeats the request.
    pub fn recover_transfer<'a>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        authority: impl Into<crate::recovery::RecoveryAuthority<'a>>,
        id: &str,
    ) -> Result<Outcome> {
        self.recover_transfer_with_admin(repo, held, authority, id, false)
    }

    /// Internal entry used by `reconcile_settled_operation`, which may lend an
    /// already-acquired `worktree-admin` handle from the settle pass.
    pub(crate) fn recover_transfer_with_admin<'a>(
        &self,
        repo: &RepoHandle,
        held: Vec<BorrowedHandle<'_>>,
        authority: impl Into<crate::recovery::RecoveryAuthority<'a>>,
        id: &str,
        allow_lent_admin: bool,
    ) -> Result<Outcome> {
        let authority = authority.into();
        let writer = authority.authority;
        let mut scope = if allow_lent_admin {
            crate::refs::adopt_worktree_admin(repo, held)?
        } else {
            crate::refs::acquire_worktree_admin(repo, held, fgos_holder_lock::Wait::Ms(5000))?
        };
        crate::recovery::leaf(&mut scope, repo)?;
        let wal = Wal::open_existing(repo.common_dir(), wal::OsFileSystem)?;
        let chain = wal.inspect(id)?;
        if !matches!(
            chain.intent().kind,
            OperationKind::RemoteFetch { .. } | OperationKind::RemotePush { .. }
        ) {
            return Err(failure("not-remote-transfer-operation"));
        }
        // `inspect` already refused a record of another repository; one of an earlier name is this one's.
        if chain.intent().writer_identity != writer {
            return Err(failure("remote-authority-mismatch"));
        }
        if let Some(o) = chain.outcome() {
            return Ok(o.clone());
        }
        let attempted = chain
            .records()
            .iter()
            .any(|r| matches!(r.phase, Phase::TargetAttempt { .. }));
        let outcome = if !attempted {
            Outcome::AbandonedBeforeAttempt
        } else {
            let observations = chain
                .intent()
                .resource_set
                .iter()
                .map(|n| {
                    Ok((
                        n.clone(),
                        tip(&direct(self, repo, &RefName::parse(n).map_err(failure)?)?),
                    ))
                })
                .collect::<Result<Vec<_>>>()?;
            Outcome::Transfer {
                acknowledged: false,
                unknown: true,
                observations,
                details: [
                    Some("outcome-unknown; query remote before any new request".to_owned()),
                    authority.recorder.map(|rec| format!("recovered by {rec}")),
                ]
                .into_iter()
                .flatten()
                .collect(),
            }
        };
        wal.append(&chain, Phase::Outcome(outcome.clone()))?;
        Ok(outcome)
    }
}

/// The recorded acknowledgement of a transfer whose chain the journal compaction removed.
fn compacted_transfer_receipt(
    id: &str,
    replayed: &Intent,
    c: &wal::CompactReceipt,
) -> Result<Receipt> {
    match c.outcome()? {
        Outcome::Transfer {
            acknowledged,
            unknown,
            ..
        } => receipt(
            id,
            replayed,
            ExpectedTip::Absent,
            false,
            Checkout::NotApplicable,
            if acknowledged {
                Remote::Acknowledged
            } else if unknown {
                Remote::Unknown
            } else {
                Remote::Rejected
            },
        ),
        _ => Err(recovery("operation-recovery-required")),
    }
}

#[cfg(test)]
mod tests {
    use super::url_has_credentials_or_controls;
    #[test]
    fn ssh_usernames_are_not_password_credentials() {
        for url in [
            "ssh://git@example.invalid/repo",
            "ssh://example.invalid/repo",
            "https://example.invalid/repo",
            "/tmp/a@b.git",
        ] {
            assert!(!url_has_credentials_or_controls(url), "{url}");
        }
        for url in [
            "ssh://git:password@example.invalid/repo",
            "ssh://git%3Asecret@example.invalid/repo",
            "https://user@example.invalid/repo",
            "https://user:secret@example.invalid/repo",
            "ssh://git@example.invalid/repo\n",
            "ssh://-oProxyCommand=x@example.invalid/repo",
            "ssh://git@-oProxyCommand=x/repo",
            "ssh://example.invalid/repo\tx",
            "ssh://example.invalid/repo?x",
        ] {
            assert!(url_has_credentials_or_controls(url), "{url}");
        }
    }
}
