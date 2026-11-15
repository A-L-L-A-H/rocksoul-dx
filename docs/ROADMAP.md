# ROCKSOUL - DX Roadmap

## Delivery contract

The five milestones describe one coherent local-first desktop product. The implementation is intentionally incremental: each milestone must leave the application runnable.

### M1 — RIOT SHELL
- [x] Tauri 2 + React/Vite application shell
- [x] Dark industrial visual system and responsive desktop layout
- [x] DECK, PIT, ARENA, GIT, WAR ROOM, NOISE navigation
- [x] Command launcher shortcut and create-task interaction
- [x] Browser preview fallback for UI development

### M2 — LOCAL CORE
- [x] SQLite database initialized in the OS app-data directory
- [x] WAL mode, schema migration, default local workspace
- [x] Project, milestone, issue, repository, agent, and event data contracts
- [x] Issue creation/status changes and repository registration
- [x] Git status/log/diff/branch snapshot commands
- [x] Milestone creation, target dates, status tracking, and project progress

### M3 — AGENT ARENA
- [x] Adapter registry for Codex, Claude Code, and OpenCode CLI, using current documented headless invocation flags
- [x] Executable discovery without shell interpolation
- [x] Isolated Git worktree per agent run
- [x] Process supervision, output events, stop action, and persisted run state

### M4 — AUTONOMOUS DX
- [x] Task-to-agent handoff from the ARENA
- [x] Agent run lifecycle, live output stream, and retained run history
- [x] Stop control for supervised agent processes
- [x] Explicit per-run approval gate with a local approval record
- [x] Validation/review states represented in the workflow
- [x] Append-only operational events for traceability
- [x] Startup recovery for agent runs interrupted by an app shutdown; retain worktrees for inspection
- [ ] Rich per-tool permission prompts and automatic post-run test-plan execution remain next iteration

### M5 — SHIP & HARDEN
- [x] Tauri packaging configuration for desktop targets
- [x] Source app icon and cross-platform icon generation step
- [x] CI matrix configured for Linux, Windows, and macOS package artifacts
- [x] CI workflow for frontend checks, Rust tests, and desktop packaging matrix
- [x] Unit tests for workflow and adapter contracts
- [x] Security defaults and operational documentation
- [ ] Generate and commit pnpm and Cargo lockfiles using the declared toolchains
- [ ] Obtain a green run of frontend checks, Rust tests, and all native packaging jobs
- [ ] Complete clean-machine installer smoke tests for each claimed platform
- [ ] Configure signing/notarization and verify release artifacts

## Definition of done

A milestone is complete only when its functionality exists in code, data is persisted where appropriate, and the relevant checks are represented in CI. Configuring a workflow is not evidence that it passed. The latest observed PR run #56 (run ID 43657814547) failed at runner startup and returned no jobs; this is an infrastructure blocker, not a test result. Track the exact release evidence and commands in [RELEASE.md](RELEASE.md).

Do not merge or tag a production release until the mandatory release gates have evidence.
