# The clock

fgOS's scheduler wakes you: a row under `scheduler.jobs` of the project's config sends one mail to your role, and the
mailbox types a line into your idle session. No session of yours has to stay busy or remember anything. With no live
observer the send is refused and no model runs.

The row, with this project's handle:

```yaml
- name: observer-clock
  argv: [fgos, mailbox, send, --to, "head:observer-<project handle>", --wake, "Time to look: run your observer turn."]
  intervalSec: 900
  switchKey: watcher.enabled
```

The owner adds it, outside a sandbox: a confined agent cannot write the project's config. A config change that sets the
whole `scheduler.jobs` list must carry the rows the list already holds.

**Keep the interval above 10 minutes (600 s).** The mailbox allows five wakes in one exchange and starts a new exchange
only after 600 s of silence. A shorter interval never leaves that silence, so the clock runs out of wakes after five.
At 900 s every wake gets a fresh allowance.

A CLI's own timer or file watch is an optional extra that lets you look sooner; the watch never depends on it.
