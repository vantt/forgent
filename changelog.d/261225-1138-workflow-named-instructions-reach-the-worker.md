### Changed

- A worker's prompt now names the task-spec and the skills its workflow declares for it (the operation's `skills` in a guide case run, never the conductor's step skill; the step `skill` for playbook units) (`Task-spec:` and `Skill:` lines, as files of the running release), for the producer and the checker, also after `--resume`. A named file the release does not ship refuses the run (`instruction-file-missing`); a task-spec filled in from the operation's id and shipped by nothing is left out.
- `fgos workflow compile` (and `--check`) refuses a task-spec, skill or persona that does not resolve.
