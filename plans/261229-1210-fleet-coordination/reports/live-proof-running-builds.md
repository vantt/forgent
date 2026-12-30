# Live proof: one machine asks another which build it runs

2026-12-30, both machines on release `sha256:90d9acb74b34` (commit `3196cd3a17`).

| Asked from | Asked | Answer |
|---|---|---|
| fg-server2 | `fgos fleet ask fg-server-sqs7es distribution.running-builds` | `done`, the project's release and commit, fgosd and message-bus running |
| fg-server (run by the owner) | `fgos fleet ask fg-server2-jdp2bv distribution.running-builds` | `done`, same release and commit |

Before fg-server was upgraded the same question answered `not-supported`, the word for a peer whose release has no such channel.

Open: `p-2mkyikghv7` (stale message-bus worker version while a new one starts), `p-oor3otdl4c` (short machine name answers `unreachable`), `p-5hzzluxivh` (an automatic release put an older build over this one).
