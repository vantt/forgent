# Checklist before the first release that carries the Store

Approved by the owner on 2026-12-27. Scope: the only project that uses fgOS is this repository, on the machines
`fg-server` and `fg-server2`. Do not release until steps 1 to 4 have passed.

| step | what | passes when |
|---|---|---|
| 1 | on main: `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo build --locked --release --workspace`, the herdr-dashboard tests | all exit 0 |
| 2 | stage a release from main and run `fgos release check` | the check passes |
| 3 | on a copy of this repository with its own HOME and state root: upgrade twice while processes of the previous release run, use the everyday verbs, `events revert-conversion`, run the previous release on the result | every verb answers, event counts and bytes match, the previous release reads the clone |
| 4 | two scratch machines, one converted and one not, syncing through git | neither loses an event |
| 5 | on the real machines: back up `.fgos` and the clone's git directory, convert one machine first (`fg-server2` or `fg-server`, the less busy one), watch a day, then the other | `fgos events status` and `fgos doctor` clean |

Known before releasing: a clone needs `fgctl upgrade` twice; between the two, every store verb refuses
`store-not-converted`. Never run the previous release's `events export` on real data (it exhausts memory).
Not covered: macOS and Windows.
