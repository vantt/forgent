---
id: p-wjowxyjj5f
title: "The herdr driver runs only on Unix: its fake-herdr tests have no Windows leg"
status: proposed
priority: P3
area: terminal-control
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

herdr has no Windows build; the terminal-control herdr driver declares no capability on Windows and every operation is refused by name (herdr is not supported on this platform). The 16 tests in packages/terminal-control/rust/tests/herdr_driver_fake.rs drive a fake herdr shell script and are Unix only; on Windows one test proves the refusal by name.

# Done when

herdr ships for Windows (or another Windows multiplexer driver is chosen), the driver declares its capabilities there, and the fake-herdr tests run on Windows with a fake that is not a shell script.

# Notes

Named gap of the Windows CI plan (phase 7). Refusal text: herdr is not supported on this platform (src/driver/herdr.rs probe).
