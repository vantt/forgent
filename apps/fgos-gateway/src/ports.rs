/// (D7) Gateway verb-chokepoint seam (tsk-7l9-2): the ONE trait a gateway
/// HTTP handler calls through to run an `fgos <verb>` invocation. This is a
/// new, sibling seam to `QuestionSource` (herdr-fgos-common) — the TUI's own
/// `fgos.rs` read calls stay on that port, untouched; a gateway route
/// calls this one instead, so both ultimately funnel through the same
/// "only ever spawn `fgos <verb>` as a subprocess, never link the core lib"
/// boundary D8 already locked, just via two different callers of the same
/// underlying CLI-shelling mechanism.
///
/// Deliberately synchronous (not `async fn`, which would need the
/// `async-trait` crate or a hand-rolled boxed future): `fgos.rs`'s own
/// `FgosCliSource` already shells out to `node bin/fgos.mjs` synchronously
/// via `std::process::Command`, so the concrete adapter
/// (`gateway::FgosCliGateway`) does the same. Axum route handlers run it
/// through `tokio::task::spawn_blocking` (see `gateway.rs`) so this
/// blocking call never stalls the async runtime's own worker threads.
pub trait VerbGateway: Send + Sync {
    /// Runs `fgos <args...> --dir <root>`, parses the resulting `fgos.v1`
    /// envelope on stdout, and returns its `data` field on exit 0 — or a
    /// `GatewayError` carrying the same closed category taxonomy CTR001's
    /// own `EXIT_CODES` defines (`packages/host-runtime/contracts/exit-codes.v1.json`) on a non-zero exit.
    fn run_verb(&self, args: &[String]) -> Result<serde_json::Value, crate::gateway::GatewayError>;

    /// Runs the verb for an agent channel (the MCP transport): the real adapter marks the child process with
    /// `FGOS_CALLER_CHANNEL=<channel>`, which the human gate door reads to refuse a grant. REST routes (the
    /// dashboard) call [`Self::run_verb`] and carry no marker. A test double that spawns nothing may keep this
    /// default, which runs the verb unmarked.
    fn run_verb_for_channel(
        &self,
        args: &[String],
        channel: &'static str,
    ) -> Result<serde_json::Value, crate::gateway::GatewayError> {
        let _ = channel;
        self.run_verb(args)
    }
}
