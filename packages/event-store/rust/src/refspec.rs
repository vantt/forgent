//! Mirror configuration is owned and journaled by Git, never by the store.
use crate::{
    errors::{Error, ErrorCode},
    walk::git_error,
};
use fgos_git::{Inspect, RepoHandle};
/// Refusal text for a recorded approval of the fetch mappings that is missing or lacks a wanted mapping.
pub const MAPPINGS_UNRECORDED: &str = "the mirror fetch mappings are not recorded for this remote: the recorded mappings are missing or differ from the wanted set; run `fgos doctor --fix`, which repairs the configured Event Store remote (`eventStore.remote`) once that remote exists; it changes nothing when another URL is recorded for that remote, and a person decides then (`fgos events status` shows both URLs)";
/// Refusal text for a Git config that lacks a wanted fetch mapping.
pub const MAPPING_MISSING: &str = "the required fetch mapping is missing; run `fgos doctor --fix` (git-publication-refspecs), which repairs the configured Event Store remote (`eventStore.remote`) once that remote exists; it changes nothing when another URL is recorded for that remote, and a person decides then (`fgos events status` shows both URLs)";
/// Refusal text for a remote whose URL is not the approved one. It prints no URL: a URL can carry credentials.
pub const REMOTE_URL_CHANGED: &str = "the fetch mapping provenance records another remote URL than the remote has now; `fgos doctor --fix` does not approve a new URL, a person decides: `fgos events status` shows the recorded URL (`facts.provenance.url`) and the current one (`remoteUrl`), with `--remote <name>` for a remote other than the configured one; if the change was not intended, set the remote back to the recorded URL";
pub fn mappings(remote: &str) -> Result<Vec<String>, Error> {
    fgos_git::publication_fetch_mappings(remote).map_err(git_error)
}
pub fn pinned_url(git: &dyn Inspect, repo: &RepoHandle, remote: &str) -> Result<String, Error> {
    let wanted = mappings(remote)?;
    let actual = git
        .configured_fetch_refspecs(repo, remote)
        .map_err(git_error)?;
    let provenance = git
        .fetch_mapping_provenance(repo, remote)
        .map_err(git_error)?;
    let provenance = provenance
        .filter(|p| wanted.iter().all(|r| p.refspecs.contains(r)))
        .ok_or_else(|| Error::new(ErrorCode::EventStoreRefspecMissing, MAPPINGS_UNRECORDED))?;
    if wanted
        .iter()
        .any(|r| !actual.iter().any(|v| v.value == r.as_bytes()))
    {
        return Err(Error::new(
            ErrorCode::EventStoreRefspecMissing,
            MAPPING_MISSING,
        ));
    }
    if git.remote_url(repo, remote).map_err(git_error)? != provenance.remote_url {
        return Err(Error::new(
            ErrorCode::EventStoreRemoteChanged,
            REMOTE_URL_CHANGED,
        ));
    }
    Ok(provenance.remote_url)
}
