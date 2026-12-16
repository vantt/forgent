//! The owners a rule unit may name: the doctrine homes of the project, the directory names under `components/` and
//! `domains/`, so an owner always names a place its rules live. `core` is an owner the crate adds itself. The
//! component authority model is the coding pack's tool and is not read here.

use std::collections::BTreeSet;
use std::path::Path;

use fgos_agent_context_engine::check::OwnerRegistry;

use super::values::names_in;

/// The `components/` and `domains/` directory names of one project.
pub struct DirectoryOwners(BTreeSet<String>);

impl DirectoryOwners {
    /// Lists the doctrine directories of the project at `root`. A project with neither has no owner but `core`.
    pub fn read(root: &Path) -> DirectoryOwners {
        DirectoryOwners(
            ["components", "domains"]
                .iter()
                .flat_map(|group| names_in(&root.join(group), true))
                .collect(),
        )
    }
}

impl OwnerRegistry for DirectoryOwners {
    fn is_owner(&self, owner: &str) -> bool {
        self.0.contains(owner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The owner registry over the real repository, which the crate's own vectors never read: they use a fixed
    /// in-memory registry, so only here does a doctrine directory and an unknown id meet the tree.
    #[test]
    fn the_real_repository_names_its_doctrine_directories_as_owners_and_refuses_an_unknown_one() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let owners = DirectoryOwners::read(&root);

        assert!(owners.is_owner("coding"));
        assert!(owners.is_owner("packaging-distribution"));
        assert!(!owners.is_owner("no-such-owner"));
    }
}
