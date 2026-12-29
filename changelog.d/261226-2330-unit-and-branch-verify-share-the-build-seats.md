A unit verify and `fgos coding verify` no longer take the machine-wide full-suite lock for a large selection: they
share the build seats, so one plan no longer waits behind another's tests. A release still runs alone. A head waiting
on a ticket now shows what it waits for on its status line.
