# `fgos ticket wait` and `fgos ticket list` replace `fgos request result`

- `fgos ticket wait <id>` returns when the ticket settles, so no shell loop is needed. It prints one line and exits
  0 (ended well), 1 (failed or a check is red) or 2 (still running at `--timeout`). `--json` gives the whole view.
- `fgos ticket list` shows every running ticket and the newest 5 settled ones, one line each.
- Every reply that issues a ticket names the wait command.
- `fgos session list` shows what each live head's running ticket is waiting on.
- The watcher no longer mails an idle lead that has an unanswered owner question.
- `fgos request result` is removed; calling it answers with the new name.
