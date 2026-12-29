//! Where the instruction files a workflow names are: the one resolution of a task-spec or a skill, for the prompt of
//! a unit run, for item discovery and for `workflow compile`. A domain's own file wins over the core one.

use std::path::{Path, PathBuf};

use fgos_execution_engine::assignment::builder::{resolve_task_spec_path, InstructionKind};
use fgos_workflow::definition::compile::{Named, NamedKind};
use serde_json::json;

use crate::wiring::unit_run_host::persona::{resolve_agent_definition, Lookup};

/// Whether a run could load what a workflow file names, by the same lookups; the reason when it could not. Read from
/// the running release, and from the compiled root when that is itself a fgOS payload: a project's own `domains/`
/// is never doctrine.
pub(crate) fn name_resolves(
    named: &Named,
    project: &Path,
    payload: Option<&Path>,
) -> Result<(), String> {
    let own = project.join("core/skills").is_dir().then_some(project);
    let roots: Vec<&Path> = payload.into_iter().chain(own).collect();
    let domain = named.domain.unwrap_or("core");
    let file = |kind| {
        roots
            .iter()
            .any(|root| instruction_file(root, kind, domain, named.name).is_some())
            .then_some(())
            .ok_or_else(|| format!("no file for domain \"{domain}\" or core"))
    };
    match named.kind {
        NamedKind::TaskSpec => file(InstructionKind::TaskSpec),
        NamedKind::Skill => file(InstructionKind::Skill),
        NamedKind::Persona => {
            let scope = json!({
                "workflowDir": named.workflow_dir.map(|d| d.to_string_lossy()),
                "owningDomain": named.domain,
            });
            let mut why = String::from("no release to search");
            for root in roots {
                match resolve_agent_definition(named.name, project, root, Some(&scope)) {
                    Ok(Lookup::Found(_)) => return Ok(()),
                    Ok(Lookup::NotFound(reason)) => why = reason,
                    Err(error) => return Err(error.message),
                }
            }
            Err(why)
        }
    }
}

pub(crate) fn instruction_file(
    root: &Path,
    kind: InstructionKind,
    domain: &str,
    name: &str,
) -> Option<PathBuf> {
    let at = |domain: &str| match kind {
        InstructionKind::TaskSpec => {
            PathBuf::from(resolve_task_spec_path(domain, name, Some(root)))
        }
        InstructionKind::Skill if domain == "core" => {
            root.join("core/skills").join(name).join("SKILL.md")
        }
        InstructionKind::Skill => root
            .join("domains")
            .join(domain)
            .join("skills")
            .join(name)
            .join("SKILL.md"),
    };
    [at(domain), at("core")].into_iter().find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_domain_s_file_wins_over_the_core_one_and_a_name_nothing_ships_has_no_path() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-instructions-{}", std::process::id()));
        for rel in [
            "core/skills/both/SKILL.md",
            "core/skills/shared/SKILL.md",
            "domains/d/skills/both/SKILL.md",
            "domains/d/task-specs/spec.md",
        ] {
            let file = &root.join(rel);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "x").unwrap();
        }
        let find = |kind, name| instruction_file(&root, kind, "d", name);
        let at = |rel: &str| Some(root.join(rel));
        assert_eq!(
            find(InstructionKind::Skill, "both"),
            at("domains/d/skills/both/SKILL.md")
        );
        assert_eq!(
            find(InstructionKind::Skill, "shared"),
            at("core/skills/shared/SKILL.md")
        );
        assert_eq!(
            find(InstructionKind::TaskSpec, "spec"),
            at("domains/d/task-specs/spec.md")
        );
        assert_eq!(find(InstructionKind::TaskSpec, "gone"), None);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
