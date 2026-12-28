//! The fetch mappings the mirrors of the event refs rest on. Git owns and journals them; this only reads what was
//! approved and refuses a remote that no longer is what was approved.
use crate::git_error;
use fgos_git::{Inspect, RepoHandle};
use fgos_store_core::error::{Error, ErrorCode};

/// Refusal text for a recorded approval of the fetch mappings that is missing or lacks a wanted mapping.
pub const MAPPINGS_UNRECORDED: &str = "the mirror fetch mappings are not recorded for this remote: the recorded mappings are missing or differ from the wanted set; run `fgos doctor --fix`, which repairs the configured Store remote (`store.remote`) once that remote exists; it changes nothing when another URL is recorded for that remote, and a person decides then (`fgos events status` shows both URLs)";
/// Refusal text for a Git config that lacks a wanted fetch mapping.
pub const MAPPING_MISSING: &str = "the required fetch mapping is missing; run `fgos doctor --fix` (git-publication-refspecs), which repairs the configured Store remote (`store.remote`) once that remote exists; it changes nothing when another URL is recorded for that remote, and a person decides then (`fgos events status` shows both URLs)";
/// Refusal text for recorded approvals none of which can be called the current one.
pub const APPROVALS_UNORDERED: &str = "the recorded approvals of the fetch mappings cannot be ordered, so none of them is current; run `fgos doctor --fix` (git-publication-refspecs), which records them again while every one names the remote's present URL; otherwise it changes nothing and a person decides";
/// Refusal text for a remote whose URL is not the approved one. It prints no URL: a URL can carry credentials.
pub const REMOTE_URL_CHANGED: &str = "the fetch mapping provenance records another remote URL than the remote has now; `fgos doctor --fix` does not approve a new URL, a person decides: `fgos events status` shows the recorded URL (`facts.provenance.url`) and the current one (`remoteUrl`), with `--remote <name>` for a remote other than the configured one; if the change was not intended, set the remote back to the recorded URL";

pub fn mappings(remote: &str) -> Result<Vec<String>, Error> {
    fgos_git::publication_fetch_mappings(remote).map_err(git_error)
}

/// The remote's URL, only while it is the one the recorded fetch mappings approve.
pub fn pinned_url(git: &dyn Inspect, repo: &RepoHandle, remote: &str) -> Result<String, Error> {
    let wanted = mappings(remote)?;
    let actual = git
        .configured_fetch_refspecs(repo, remote)
        .map_err(git_error)?;
    let provenance = git
        .fetch_mapping_provenance(repo, remote)
        .map_err(|e| {
            if e.cause == "fetch-provenance-order-unknown" {
                Error::new(ErrorCode::StoreRefspecMissing, APPROVALS_UNORDERED)
            } else {
                git_error(e)
            }
        })?
        .filter(|p| wanted.iter().all(|r| p.refspecs.contains(r)))
        .ok_or_else(|| Error::new(ErrorCode::StoreRefspecMissing, MAPPINGS_UNRECORDED))?;
    if wanted
        .iter()
        .any(|r| !actual.iter().any(|v| v.value == r.as_bytes()))
    {
        return Err(Error::new(ErrorCode::StoreRefspecMissing, MAPPING_MISSING));
    }
    if git.remote_url(repo, remote).map_err(git_error)? != provenance.remote_url {
        return Err(Error::new(
            ErrorCode::StoreRemoteChanged,
            REMOTE_URL_CHANGED,
        ));
    }
    Ok(provenance.remote_url)
}
