# Boundary map: what is Store, what is its users'

Owner, 2026-12-26: a restructure this large must be strict about component authority, and logic of the users that leaked into
the store must be found again and divided clearly. This map is the input of phases 3, 4 and 9 to 15; phase 23 checks it row by row.
Read by searching `packages/event-store/rust/src` and every user of the crate on 2026-12-26 at `4a2d267aa1`; nothing was run.

## The test for one line of code

1. Would it change if another component changed what its events **mean**? Then it belongs to that component.
2. Would it change if **git, SQLite, a lock or the link** were replaced? Then it belongs to that adapter.
3. Would it change if **who calls, or when**, changed (a command, a worker, a session end)? Then it belongs to the host.
4. Otherwise, and only then, it is the store's core.

## Leaks into the store

| # | What leaked | Where today | Goes to | Phase |
|---|---|---|---|---|
| X2 | Names `work.` and `decision` in the registry's rules | `registry.rs:96-114` | the ledger's own declaration | 3 |
| X3 | Old work layout read with every read, and the tracked fence `.fgos/events` | `legacy.rs`, `legacy_import.rs`, `fence.rs`, `read.rs` | the separate legacy door in the git adapter | 7, 10 |
| X4 | Branch and local scopes, promotion at land | `promote.rs`, `order.rs`, `publish.rs`, `walk.rs` | removed; old promote events stay readable | 3 |
| X5 | One shared ledger for many owners | ledger `project` | one ledger per owner | 13, 15 |
| X6 | Green release checks inside the supervision queue | `queue.rs`, `check_green` | its own module and ledger | 13 |
| L1 | The store lists every user and embeds their contract files when it is compiled, so it depends on components above it | `contracts/consumers.v1.json`, `build.rs`, `registry.rs` | each owner keeps its declaration; the program that opens the store hands them in | 3, 12 |
| L2 | "Dispatched worker", "end of a command", "session shutdown" decide when to seal and publish | `lifecycle.rs`, `Policy` | the host decides when to call; the store only knows the age of its data and its copies | 10, 19 |
| L3 | The project's secret configuration is looked up inside append | `append.rs:221-265`, `fgos_config::secrets_seam` | the host builds the masker; the core requires one | 3, 10 |
| L4 | A path inside the project, `.fgos/cache`, for the store's own cache | `clone.rs:80-88` | gone with the cache | 12 |
| L5 | Old porting events named in export and import | `export.rs:157`, `legacy_import.rs:86` | the legacy door | 7 |
| L6 | The store's errors name `fgos doctor --fix` and doctor rows | `locks.rs:169`, `refspec.rs:8-12`, `identity.rs:235` | the store names the condition; the host adds the way out, from one place | 3, 10 |

## The store's work done by its users

| # | What is done outside | Where today | Goes to | Phase |
|---|---|---|---|---|
| X1 | Claims, presence and mail bodies take the store's lock | `backlog_door.rs`, `mailbox_body.rs` | their own locks | 4 |
| Y1 | Opening and reading assembled by hand: four places in the discussion, and two it missed (`KeeperHistory`, the knowledge record) | `identity_log.rs`, `queue.rs`, `event_reader.rs`, `clone.rs`; `supervision.rs:4464`, `knowledge.rs:258` | the one door | 9 to 11 |
| Y2 | The caller chooses where the cache lives | `identity_log.rs`, `clone.rs` | gone | 12 |
| Y3 | Every command folds from zero | `Door::view`, `Queue::fold`, questions, `KeeperHistory` | kept state; the component gives only its rule | 13 to 15 |
| M1 | Four different judgements of "is what I read complete" | `identity_log.rs:229`, `queue.rs:534-540`, `supervision.rs:4479`, `event_reader.rs:62` | the store says what is missing; the component only decides what to do about it | 9 to 11 |
| M2 | Five retry loops around "the store moved" | `score.rs`, `choice/event-log`, `queue.rs:384`, `knowledge.rs:288`, `supervision.rs:4538` | the conditional write | 11, 13, 15 |
| M3 | Mail keeps its own position per clone and number to find what is new | `mailbox_ingest.rs:344-395` | the store hands over what is new; mail keeps only its own "held back" reasons | 15 |
| M5 | Parts of the store borrowed for other work: its pinned remote address, its hash, its platform check, its files | `mailbox_body.rs:115`, `backlog_door.rs:1540`, `questions.rs:187`, `init.rs:248`, `mailbox_hook.rs:320` | address: git; hash: the shared hash crate; platform and state: one answer of the door | 4, 10 |
| M6 | The knowledge record never checks that what it read is complete | `knowledge.rs:254` | the door always says so | 10 |
| M4 | The watcher switches on the store's walk cache | `supervision.rs:6346, 6519`, `WalkMemo` | gone with the walk on every read | 11, 12 |

If the allocator of plan `261226-1826` is on main by then, its ledger adapter is one more row of Y1 and M2, and its seat one more
family of G1.

## Between git and its users

| # | What | Where today | Goes to | Phase |
|---|---|---|---|---|
| G1 | Git's port names the ref families of the store and the mailbox, and one lock for all | `publication.rs:31, 96, 1616`, `repository_config.rs:61`, `remote.rs:12-28`, `wal.rs:1410` | a table of ref families, prefix, lock and fetch mapping, that each owner declares and the host hands in | 4 |

## Not a leak, checked

- The machine id and clone id in the envelope: they say who wrote, which is the store's own order.
- `ts` in the envelope: the store never orders by it alone and never judges age for a component.
- Human gates read the writing clone (`human-gate/rust/src/project.rs:148`) to decide whose approval counts: that is a rule of the
  gate, on a public field of the envelope.
- When mail is fetched (`mailbox_hook.rs`): the mailbox's own schedule.

## Where each part of the store ends up

| Subcomponent | Hexagon value | Holds | Must not hold |
|---|---|---|---|
| `store-core` | kernel | envelope, order, ledger declaration, ports, rules of sync, pace and floors | input or output of any kind, a component's name, git's words |
| `store-sqlite` | infra | local storage, every SQL statement | rules of sync, order or pace |
| `store-git` | infra | the durable place on git, the legacy door | when to push, which ledger goes |
| `store-open` | entry | putting the adapters into the ports, conversion | rules; anything a component would import |

A component imports `store-core` only and is **handed** an open ledger. Only a program's entry (`apps/fgos`, the coding pack's
`main.rs`) opens a store. The opening half is a new crate, `packages/store/rust/open`; the old crate stays `infra` until phase 12, because its present
users would break the rule. Judged on 2026-12-26 with `fgos coding authority check --plan`: this arrangement gives 0 violations over
13 files; a component that opens the store itself is refused (3 of 3 cases tried).
