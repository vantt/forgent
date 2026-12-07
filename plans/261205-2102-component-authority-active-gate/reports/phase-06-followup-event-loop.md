# Follow-up: one read-then-append loop

The keeper history and the authority score each carried a copy of "read the stream, append after the cover read, retry on a stale cursor". Both now call the clone door in `apps/fgos/src/wiring/event_store_clone.rs`:

- `EventStoreClone::read_stream(stream)`: the project-stream read (store origin plus `read`).
- `EventStoreClone::append_after_read(stream, writer, attempts, next)`: runs `next` (read, then the cover, event and a return value), appends, retries on a stale cursor; fails as `AppendFault::Stale` or `AppendFault::Refused`.

Callers keep their own error words. Layering: the helper lives in the wiring layer, so `fgos-component-authority` and the event-store crate are untouched. Net -8 lines.

The keeper history now reads through the clone's driver instead of a second `GitDriver::open_at`; keeper and authority tests are green.
