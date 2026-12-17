//! Observe declarations wiring: the declarations each crate embeds travel inside the binary, because an installed
//! host has no `packages/` tree. The composition root injects the list the same way `metrics_sources` injects sources.

use fgos_observe::record::registry::{load_registry, EmbeddedDeclaration, Registry, RegistryError};
use std::path::Path;

/// The kinds and attrs the owner-question record source projects, declared by `fgos-questions`.
const QUESTIONS_DECLARATION: EmbeddedDeclaration = EmbeddedDeclaration {
    label: "fgos-questions",
    json: fgos_questions::record::OBSERVE_KINDS,
};

/// The kinds the supervision crate declares: the watcher tick and supervisor wake spans and the discussion status.
const SUPERVISION_DECLARATION: EmbeddedDeclaration = EmbeddedDeclaration {
    label: "fgos-supervision",
    json: include_str!("../../../../packages/supervision/rust/observe-kinds.json"),
};

/// The locate call record `fgos.doc.locate`, declared by `fgos-documentation`.
const DOCUMENTATION_DECLARATION: EmbeddedDeclaration = EmbeddedDeclaration {
    label: "fgos-documentation",
    json: fgos_documentation::OBSERVE_KINDS,
};

/// The land attempt `fgos.land.attempt` and the land refusal names, declared by `fgos-land`.
const LAND_DECLARATION: EmbeddedDeclaration = EmbeddedDeclaration {
    label: "fgos-land",
    json: fgos_land::OBSERVE_KINDS,
};

/// The per-start record `fgos.start.context`, declared by `fgos-agent-start-context`.
const START_CONTEXT_DECLARATION: EmbeddedDeclaration = EmbeddedDeclaration {
    label: "fgos-agent-start-context",
    json: fgos_agent_start_context::OBSERVE_KINDS,
};

/// Every declaration a crate embeds with `include_str!`. Each owner adds its own entry next to its kinds.
pub fn embedded_declarations() -> Vec<EmbeddedDeclaration> {
    vec![
        fgos_observe::record::store::HEALTH_DECLARATION,
        fgos_observe::friction::FRICTION_DECLARATION,
        fgos_observe::case_journal::CASE_DECLARATION,
        fgos_observe::metrics_cli::snapshot::SNAPSHOT_DECLARATION,
        fgos_observe::eval_journal::EVAL_DECLARATION,
        fgos_observe::sources::transcript_records::TRANSCRIPT_DECLARATION,
        fgos_observe::sources::transcript_citations::CITATION_DECLARATION,
        fgos_run_result::RUN_DECLARATION,
        super::observe_sources::SOURCES_DECLARATION,
        QUESTIONS_DECLARATION,
        SUPERVISION_DECLARATION,
        LAND_DECLARATION,
        DOCUMENTATION_DECLARATION,
        START_CONTEXT_DECLARATION,
    ]
}

/// The merged registry: the embedded list, the payload's `observe/kinds` files and the project's own.
#[allow(dead_code)] // The query and write verbs that call it arrive in later phases.
pub fn build_registry(
    payload_root: Option<&Path>,
    project_root: Option<&Path>,
) -> Result<Registry, RegistryError> {
    load_registry(&embedded_declarations(), payload_root, project_root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_list_merges_with_the_shared_names() {
        let registry = build_registry(None, None).expect("embedded declarations must merge");
        assert!(registry.has_subject_kind("plan"));
        assert!(registry
            .kind(fgos_observe::record::store::HEALTH_KIND)
            .is_some());
        assert!(registry
            .kind(fgos_observe::friction::RECORDED_KIND)
            .is_some());
        assert!(registry.has_subject_kind("work"));
        assert!(registry.has_subject_kind("question"));
        assert!(registry.kind("fgos.question.answered").is_some());
        assert!(registry.kind("fgos.watcher.tick").is_some());
        assert!(registry.kind("fgos.supervisor.wake").is_some());
        assert!(registry.kind("fgos.land.attempt").is_some());
        assert!(registry.kind("fgos.discussion.status").is_some());
        assert!(registry.kind("fgos.doc.locate").is_some());
        assert!(registry
            .kind(fgos_observe::case_journal::OPENED_KIND)
            .is_some());
        assert!(registry
            .kind(fgos_observe::case_journal::CLOSED_KIND)
            .is_some());
        assert!(registry
            .kind(fgos_observe::metrics_cli::snapshot::SNAPSHOT_KIND)
            .is_some());
    }
}
