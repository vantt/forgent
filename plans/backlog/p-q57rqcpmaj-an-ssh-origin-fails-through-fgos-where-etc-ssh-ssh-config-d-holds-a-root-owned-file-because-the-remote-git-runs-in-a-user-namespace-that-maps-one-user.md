---
id: p-q57rqcpmaj
title: An ssh origin fails through fgOS where /etc/ssh/ssh_config.d holds a root-owned file, because the remote git runs in a user namespace that maps one user
status: proposed
area: git
workType: bug
created: 2027-01-01
createdBy: lead:fgos-4wll@fg-server2
---

# Why

fgOS runs remote git in a user namespace that maps only the caller's uid. A root-owned file such as /etc/ssh/ssh_config.d/20-systemd-ssh-proxy.conf (systemd ships it on current Ubuntu) then reads as owned by nobody, and ssh refuses with 'Bad owner or permissions'. Plain git with the same origin works, fgOS answers claim-git-unavailable remote-advertisement-failed. A project whose origin is an ssh address cannot use claims, the seat or presence on such a host. Seen on 2027-01-01 in a virtual machine of a rehearsal; this project's own origin is https and is not affected.

# Done when

On a host with that file, a project with an ssh origin takes and releases a claim through fgOS, shown by a test or a recorded run; or fgos doctor names the cause and the remedy.

# Notes

Evidence: finding 5 of plans/261226-1826-allocator-ledger-and-board/reports/rehearsal-270101-1536-stage-2-result.md. Workaround used there: an ssh wrapper that runs ssh -F with the user's own config.
