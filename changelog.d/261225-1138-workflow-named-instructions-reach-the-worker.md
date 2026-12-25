### Changed

- A worker's prompt now names the task-spec and the step skill its workflow declares (`Task-spec:` and `Skill:` lines, as files of the running release), for the producer and the checker, also after `--resume`. A named file the release does not ship refuses the run (`instruction-file-missing`); a task-spec filled in from the operation's id and shipped by nothing is left out.
- `fgos workflow compile` (and `--check`) refuses a task-spec, skill or persona that does not resolve.
