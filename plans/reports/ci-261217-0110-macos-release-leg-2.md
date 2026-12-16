# macOS cross-os leg, release run 49780549871

Cause of `cancelled`: the `cargo test` step of `cross-os (macos-latest)` hung until the 60 minute job limit. `fgos-workflow`'s lock test `reading_the_advance_status_never_makes_an_advance_see_the_lock_held` runs a reader thread loop that stops only when the taker loop ends; the native lock does not exist on macOS, so the taker panicked and the scoped join waited on the reader forever (its sibling `an_advance_holder_killed...` failed first). Everything else in the Rust suite finished within about 6 minutes.

No macOS asset exists by design: `release-assets.yml` builds only linux-gnu and windows-msvc, `release-targets.mjs` has no darwin row, the spec says macOS is not published, and `release.yml` publish treats `macos-latest` jobs as non-deciding.

Changes: exclude `fgos-workflow` from the macOS cargo run (same rule as the other lock-bound crates), step time limits on `cargo test` (25 min) and `npm test` (30 min), and a deterministic fixture for `containment_conformance::macos_tree::tree_ends` (escapee is only scanned after its launching subshell exited; the failure was a race on the slow runner). Spec exclusion list updated.

CI (branch fix/macos-release-leg-2, run 49847443293, macOS job rerun 3): `cargo test` step green. `npm test` step red: `scripts/lib/release-artifact.mjs` `nativeAddonComponent` throws "Native addon release target unsupported" on darwin, because the Node suite stages the addon through the release target table. Needs an owner decision (add a darwin target, or run only the cargo steps on macOS).

Linux addon digest mismatch in that run (not branch caused; same mismatch seen on main run 49792622262): the two Linux jobs ran on different runner image versions, gcc-11 11.4.0-1ubuntu1~22.04.3 vs .4 and libc6-dev 2.35-0ubuntu3.18 vs .19. The two .so files differ in exactly 20 bytes, the GNU build-id note. The build-id is hashed by ld over the content including `.comment` (holds the gcc version string); `normalizeNativeAddon` removes `.comment` afterwards, so the hash stays different. Fix candidate: also drop `.note.gnu.build-id` in `normalizeNativeAddon` or link with `--build-id=none`.
