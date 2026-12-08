# pi output-token bound: facts

pi version checked: 1.4.0 (`pi --version`), 2026-12-08. All runs used a throwaway `PI_CODING_AGENT_DIR` under the
session scratchpad, a local HTTP server standing in for the OpenRouter `baseUrl` (answers 402 and logs the request
body), and no real account directory.

## (a) Launch flag or environment variable

`pi --help` lists `--thinking`, `--mode`, `--offline` and the `PI_*` variables `PI_CODING_AGENT_DIR`,
`PI_CODING_AGENT_SESSION_DIR`, `PI_PACKAGE_DIR`, `PI_OFFLINE`, `PI_TELEMETRY`, `PI_SHARE_VIEWER_URL`. No max-token flag
and no output-cap variable appears. Answer: no, so `runner.yaml` is not changed.

## (b) `models.json` `modelOverrides.<id>.maxTokens`

Baseline (`models.json` with only `baseUrl` and `apiKey` for provider `openrouter`):
`pi -p --offline --no-session --provider openrouter --model deepseek/deepseek-v4-flash` sent
`"max_completion_tokens":943717` (the model's `max-out` 943.7K in `pi --list-models`).

With `"modelOverrides":{"deepseek/deepseek-v4-flash":{"maxTokens":4096}}` added: `pi --list-models` shows `max-out 4.1K`
for that id, and the same run sent `"max_completion_tokens":4096`.

Answer: yes. An override whose id is not in `pi --list-models` was not exercised; the list shows `deepseek/deepseek-v4-flash`
and `deepseek/deepseek-v4-pro` but not `deepseek/deepseek-v4.1-flash` (the id in `modelPools.deepseek`), so the owner must
check each id against their own `pi --list-models` (the model list can change by pi version and network refresh).
