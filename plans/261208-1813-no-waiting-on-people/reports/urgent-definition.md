# Urgent definition and where an item reaches a lead

Date: 2026-12-08. Finding: **no code path hands an item to a lead that already exists.** The row closes by evidence.

## Code points where an item reaches a lead

| Point | What it does | Can it reach a busy lead? |
|---|---|---|
| `wake.rs` `admit_ready` | Orders ready plans (`portfolio::order`: priority first, so `P0` first), then starts a **fresh** head `lead-<plan-name>` through `ports.start.start("lead", ..)`. An existing holder of that role makes the plan `lead-role-unavailable` (judgement). | No. It never types into, stops or reuses a lead. A live lead only counts against `held-max-leads`; its activity is not read. |
| `wake.rs` `decide` | `coordination-handoff` / `coordination-chore` events (kinds in `queue.rs`) are never filtered as capacity events, so they leave judgement to the supervisor and start or reuse the **supervisor** head only. | No lead is addressed. |
| `wake.rs` `stoppable` / `close_finished` | The only readers of `Activity` (`Busy`, `Idle`, `Unknown`): a `Busy` or `Unknown` head is never stopped. | Protects, never delivers. |
| `keeper.rs` `sleep_orders`, `release_orders` | Read `Activity` to sleep or rotate an idle head; no item is delivered. | No. |
| `sources.rs` | Projects running plans into keeper records; names a lead only to read its liveness. | No. |
| `apps/fgos/src/wiring/supervision.rs` `activity` / `pane_activity` | Adapter of the `Activity` port (running ticket or working/blocked pane = `Busy`). | Adapter only. |
| Mail to a lead | A mail wake is the session-host door, not supervision; the supervisor skill is the only caller and decides by hand. | Skill text only. |

## Definition

Urgent = plan priority `P0` (stop-and-wake D4). The guard that exists: admission order puts `P0` first, a held plan
is a named hold (`held-no-lane`, `held-max-leads`), and a freed lane (`lane-freed`) re-runs admission so the `P0`
plan takes it first. A busy or unknown lead is never typed into or stopped by admission.

## Debt (criterion 7, `debt-ok`)

A wider definition is not enforced: `coordination-chore` events and a mail wake of a lead carry no priority, so
"urgent" there stays supervisor judgement (skill text). Enforcing it needs a source that owns handoffs with a
priority field; a new store would be a new mechanism, so it is named debt and not built. The yield design
(`stop-wake-never-fire/p06`, `27f1659314`) stays rejected: a lead's yield frees no lane.
