---
# obelus-wr4y
title: Log the git revision in the startup line
status: todo
type: task
priority: low
created_at: 2026-12-02T14:05:40Z
updated_at: 2026-12-02T14:05:40Z
parent: obelus-255b
---

Spawned by obelus-xeik. The startup line logs `package_version` from the workspace version, which stays at 0.1.0 while obelus ships as a flake input that moves by git revision. So the line cannot tell two builds apart. Inject the git revision at build time through the flake and log it alongside the package version.

- [ ] Both binaries' startup line names the git revision they were built from
