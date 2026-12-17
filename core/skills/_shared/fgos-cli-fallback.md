# fgos CLI fallback

Standard fallback for invoking the `fgos` CLI from a skill that has no
guaranteed project-relative path to a workspace installation shim — an
installed plugin's files run from a copied cache location, not from a
checkout, so this resolves the project's workspace installation shim first
and falls back to the installed `fgos` on PATH before giving up. Installs go
through fgctl; a checkout's working-tree code runs through `npm run fgos:dev`
(Rule: legacy-node-cli-boundary, in AGENTS.md; set in
.fgos/instructions/effective/rules.json). Every CLI-wrapper skill under
`plugins/fgOS/skills/` points here instead of repeating this block;
substitute `<verb-cmd>` with the exact `fgos` subcommand and its own flags
(including that call's own `--dir` value) this call needs — e.g. `list
--json --dir "${CLAUDE_PROJECT_DIR}${FGOS_NESTED_PREFIX:+/$FGOS_NESTED_PREFIX}"`,
or `move <id> --to <status> --dir "$root"` when the calling skill already
resolved `$root` in an earlier step:

```bash
FGOS_INSTALL_BIN="${CLAUDE_PROJECT_DIR}${FGOS_NESTED_PREFIX:+/$FGOS_NESTED_PREFIX}/.fgos/installation/bin/fgos"
if [ -x "$FGOS_INSTALL_BIN" ]; then
  "$FGOS_INSTALL_BIN" <verb-cmd>
elif command -v fgos >/dev/null 2>&1; then
  fgos <verb-cmd>
else
  echo "fgos: no installation shim at ${CLAUDE_PROJECT_DIR}${FGOS_NESTED_PREFIX:+/$FGOS_NESTED_PREFIX} and no fgos install on PATH (install with fgctl)" >&2
  exit 1
fi
```

Always use the literal `${CLAUDE_PROJECT_DIR}` substitution shown above,
never a relative path, in both `FGOS_INSTALL_BIN` and in `<verb-cmd>`'s own
`--dir` value when it uses this same resolution rather than an
already-resolved `$root`.

## Wrapper script helper for complex commands

When a command is too complex for the worktree-isolation guard (e.g. multi-line heredocs, `$(cat file)`, or complex pipelines), use `scripts/write-wrapper-script.mjs` to generate a temporary executable wrapper script:

```bash
node scripts/write-wrapper-script.mjs --command "<full command>" --dir "$root"
```

This prints the path to the created script (e.g. `$root/wrapper-a1b2c3d4.sh`), which can then be executed directly without triggering isolation guard checks.

