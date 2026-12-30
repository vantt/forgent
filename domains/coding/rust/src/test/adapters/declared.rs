//! The adapter a project declares under `verify.tests.adapters.<name>`: not built yet. It lists nothing it knows, so
//! its tests always count as to be run, and it refuses to run them.

use crate::settings::TestSettings;
use crate::test::adapter::{Adapter, ReadyRequest, RunOutcome, RunRequest, Unit};
use crate::test::run::Refusal;
use std::path::Path;

pub(crate) struct DeclaredAdapter {
    name: String,
}

impl DeclaredAdapter {
    pub(crate) fn new(name: &str) -> Self {
        DeclaredAdapter {
            name: name.to_owned(),
        }
    }

    fn not_built(&self) -> Refusal {
        Refusal {
            code: "adapter-not-built",
            detail: format!(
                "the declared adapter \"{}\" is not built yet: its tests cannot run",
                self.name
            ),
        }
    }
}

impl Adapter for DeclaredAdapter {
    fn name(&self) -> &str {
        &self.name
    }

    fn list(&self, _root: &Path, _settings: &TestSettings) -> Result<Option<Vec<Unit>>, String> {
        Ok(None)
    }

    fn ready(&self, request: &ReadyRequest<'_>) -> Result<(), Refusal> {
        if request.selected {
            return Err(self.not_built());
        }
        Ok(())
    }

    fn run(&self, _request: &RunRequest<'_>) -> Result<RunOutcome, Refusal> {
        Err(self.not_built())
    }
}
