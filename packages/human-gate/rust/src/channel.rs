//! Which answers are a human's. An approving answer grants only when it came through a human channel: a terminal
//! with no agent CLI among its process ancestors (the questions owner check passed, no route), the dashboard
//! (`gateway:<caller>`), or the Claude Code hook on the real `AskUserQuestion` result (`hook:claude`, or forwarded to the host by a confined
//! head: `hook:claude-forwarded[-unchecked]`). An answer
//! relayed by the secretary or a shaper, or one an external channel attested (`answerer`), is recorded by the
//! questions door but never grants.

/// The environment variable the gateway sets on every verb it runs for an agent channel.
pub const CHANNEL_ENV: &str = "FGOS_CALLER_CHANNEL";
/// The value of [`CHANNEL_ENV`] for a verb the gateway runs for MCP.
pub const MCP: &str = "mcp";
/// The route the Claude Code `AskUserQuestion` hook records.
pub const HOOK_CLAUDE: &str = "hook:claude";
/// The routes of that hook's result when a confined head forwarded it to the host.
pub const HOOK_CLAUDE_FORWARDED: [&str; 2] =
    ["hook:claude-forwarded", "hook:claude-forwarded-unchecked"];
/// The route prefix of a dashboard answer.
pub const GATEWAY_PREFIX: &str = "gateway:";

/// The calling process's channel, as the gateway marked it. It can only lower privilege: no value of it lets a
/// caller do more.
pub fn caller_channel() -> Option<String> {
    std::env::var(CHANNEL_ENV).ok().filter(|v| !v.is_empty())
}

/// Whether the caller runs for an agent channel that never grants.
pub fn is_agent_channel(channel: Option<&str>) -> bool {
    channel == Some(MCP)
}

/// Whether an answer recorded with route `via`, and attested by an external answerer when `external`, came from a
/// human channel.
pub fn is_human_route(via: Option<&str>, external: bool) -> bool {
    if external {
        return false;
    }
    match via {
        None => true,
        Some(route) => {
            route == HOOK_CLAUDE
                || HOOK_CLAUDE_FORWARDED.contains(&route)
                || route.starts_with(GATEWAY_PREFIX)
        }
    }
}
