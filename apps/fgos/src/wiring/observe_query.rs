//! The composition root's side of `fgos metrics record|query`: the declarations the binary embeds, the record
//! sources it can reach, and the config door that resolves a definition's `configKey` parameters. Observe never
//! reads config; it asks this environment.

use super::agents::PayloadRoot;
use super::metrics_sources::build_host_record_sources;
use super::observe_declarations::embedded_declarations;
use fgos_observe::friction::UnsettledSource;
use fgos_observe::metrics_cli::RecordEnvironment;
use fgos_observe::record::registry::EmbeddedDeclaration;
use fgos_observe::sources::claude_transcripts::{
    ClaudeTranscriptsSource, TRANSCRIPT_CONFIG_DIRS_ENV,
};
use fgos_observe::sources::transcript_citations::{TranscriptCitationSource, MAX_BYTES_KEY};
use fgos_observe::RecordSource;
use fgos_run_result::{RunProjectionSource, RunResultSource};
use serde_json::Value;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// The active release's payload tree (`core/**/observe/kinds`, `domains/**/observe/kinds`) is found through the
/// one payload resolver the composition root hands in, never PATH or cwd.
pub struct HostRecordEnvironment {
    pub payload_root: PayloadRoot,
}

impl RecordEnvironment for HostRecordEnvironment {
    fn embedded_declarations(&self) -> Vec<EmbeddedDeclaration> {
        embedded_declarations()
    }

    /// No payload (a host run outside any release, such as a test binary) reads only the embedded and project
    /// declarations; a kind declared only in the payload then answers `kind-undeclared`, which names it.
    fn payload_root(&self) -> Option<PathBuf> {
        (self.payload_root)().ok()
    }

    fn record_sources(&self) -> Vec<Box<dyn RecordSource>> {
        let mut sources: Vec<Box<dyn RecordSource>> = vec![
            Box::new(ClaudeTranscriptsSource::new()),
            Box::new(TranscriptCitationSource::new(
                citation_config_dirs(
                    std::env::var_os(TRANSCRIPT_CONFIG_DIRS_ENV).as_deref(),
                    std::env::var_os("HOME").as_deref(),
                    std::env::var_os("CLAUDE_CONFIG_DIR").as_deref(),
                ),
                Box::new(scan_max_bytes),
            )),
            Box::new(UnsettledSource::new()),
            Box::new(RunProjectionSource::new()),
            Box::new(RunResultSource::new()),
        ];
        sources.extend(build_host_record_sources());
        sources
    }

    fn config_number(&self, root: &Path, key: &str) -> Result<Option<f64>, String> {
        let value = fgos_config::provider::effective_value(root, key)
            .map_err(|refusal| format!("{}: {}", refusal.reason, refusal.detail))?;
        value.as_ref().map(number).transpose()
    }
}

/// The Claude config directories the citation scan reads: every absolute entry of the `:`-joined
/// [`TRANSCRIPT_CONFIG_DIRS_ENV`] when it names one (the `project-transcripts` grant sets it to the stores whose
/// transcript directories it bound), otherwise the one config directory of this process as before.
fn citation_config_dirs(
    granted: Option<&OsStr>,
    home: Option<&OsStr>,
    claude_config_dir: Option<&OsStr>,
) -> Vec<PathBuf> {
    // The grant joins UTF-8 path strings with `:`; this is not a search path.
    let named: Vec<PathBuf> = granted
        .and_then(OsStr::to_str)
        .map(|value| {
            value
                .split(':')
                .map(PathBuf::from)
                .filter(|dir| dir.is_absolute())
                .collect()
        })
        .unwrap_or_default();
    if !named.is_empty() {
        return named;
    }
    fgos_identity::cli_dirs::claude_config_dir(home, claude_config_dir)
        .into_iter()
        .collect()
}

/// The transcript citation scan's byte cap for the project at `root`, from its effective config.
fn scan_max_bytes(root: &Path) -> Result<u64, String> {
    let value = fgos_config::provider::effective_value(root, MAX_BYTES_KEY)
        .map_err(|refusal| format!("{}: {}", refusal.reason, refusal.detail))?;
    value
        .as_ref()
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("expected a byte count, found {value:?}"))
}

fn number(value: &Value) -> Result<f64, String> {
    value
        .as_f64()
        .ok_or_else(|| format!("expected a number, found {value}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn no_payload() -> Result<PathBuf, String> {
        Err("no release".to_owned())
    }

    fn a_payload() -> Result<PathBuf, String> {
        Ok(PathBuf::from("/payload"))
    }

    #[test]
    fn the_payload_tree_is_the_resolved_release_root_and_absent_when_none_resolves() {
        let found = HostRecordEnvironment {
            payload_root: a_payload,
        };
        assert_eq!(found.payload_root(), Some(PathBuf::from("/payload")));
        let missing = HostRecordEnvironment {
            payload_root: no_payload,
        };
        assert_eq!(missing.payload_root(), None);
    }

    // The grant joins its directories with `:`, which a Windows drive path (`C:\x`) also holds; the grant has no
    // Windows spelling yet (named gap: backlog row p-olugf3oz6s).
    #[cfg(unix)]
    #[test]
    fn the_citation_scan_reads_every_granted_config_dir_and_otherwise_its_own() {
        let home = Some(OsStr::new("/home/u"));
        let own = Some(OsStr::new("/home/u/.fgos/private/claude-seat"));
        assert_eq!(
            citation_config_dirs(Some(OsStr::new("/a/claude:relative:/b/.claude")), home, own),
            [PathBuf::from("/a/claude"), PathBuf::from("/b/.claude")],
            "absolute entries only, in order"
        );
        for unset in [None, Some(OsStr::new("")), Some(OsStr::new("relative"))] {
            assert_eq!(
                citation_config_dirs(unset, home, own),
                [PathBuf::from("/home/u/.fgos/private/claude-seat")],
                "{unset:?}: the process's own config dir"
            );
        }
        assert_eq!(
            citation_config_dirs(None, home, None),
            [PathBuf::from("/home/u/.claude")]
        );
        assert!(citation_config_dirs(None, None, None).is_empty());
    }

    #[test]
    fn a_config_value_is_read_as_a_number_and_anything_else_is_named() {
        assert_eq!(number(&json!(60)).unwrap(), 60.0);
        assert_eq!(number(&json!(0.5)).unwrap(), 0.5);
        assert!(number(&json!("sixty"))
            .unwrap_err()
            .contains("expected a number"));
    }

    #[test]
    fn the_host_environment_embeds_the_same_declarations_the_registry_merges() {
        let names: Vec<&str> = HostRecordEnvironment {
            payload_root: no_payload,
        }
        .embedded_declarations()
        .iter()
        .map(|d| d.label)
        .collect();
        assert_eq!(
            names,
            [
                "fgos-observe-health",
                "fgos-observe-friction",
                "fgos-observe-case",
                "fgos-observe-snapshot",
                "fgos-observe-eval",
                "fgos-observe-transcripts",
                "fgos-observe-transcript-citations",
                "fgos-run-result",
                "fgos-host-sources",
                "fgos-questions",
                "fgos-supervision",
                "fgos-land",
                "fgos-documentation",
                "fgos-agent-start-context"
            ]
        );
    }

    #[test]
    fn every_kind_a_host_record_source_states_is_declared_by_the_embedded_list() {
        let registry = crate::wiring::observe_declarations::build_registry(None, None).unwrap();
        let env = HostRecordEnvironment {
            payload_root: no_payload,
        };
        let sources = env.record_sources();
        assert!(!sources.is_empty());
        for source in &sources {
            registry.check_source_kinds(source.as_ref()).unwrap();
        }
    }

    #[test]
    fn a_source_stating_an_undeclared_kind_is_refused_by_name() {
        struct Stray;
        impl RecordSource for Stray {
            fn source_id(&self) -> &'static str {
                "stray"
            }
            fn kinds(&self) -> &[&str] {
                &["fgos.stray.kind"]
            }
            fn records(
                &self,
                _: &Path,
                _: &fgos_observe::Window,
            ) -> Result<Vec<fgos_observe::record::types::Record>, fgos_observe::SourceError>
            {
                Ok(Vec::new())
            }
        }
        let registry = crate::wiring::observe_declarations::build_registry(None, None).unwrap();
        let refusal = registry.check_source_kinds(&Stray).unwrap_err();
        assert!(refusal.contains("stray") && refusal.contains("fgos.stray.kind"));
    }
}
