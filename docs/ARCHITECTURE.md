# Architecture

## Product boundary

ROCKSOUL - DX is a local-first work-management and agent-coordination layer. It does not replace Git itself, remote hosting, or a developer's chosen model provider. It coordinates local repositories, tasks, project plans, CLI agents, validation, and operational history.

## Runtime

- React + Vite render the desktop interface.
- Tauri 2 owns the native window and IPC boundary.
- Rust commands validate inputs and perform filesystem, SQLite, Git, and process operations.
- SQLite is the local source of truth for projects, milestones, issues, agent runs, approvals, and activity; WAL mode allows concurrent readers while writes are serialized.
- AI providers are adapters around locally installed CLI tools.

## Data flow

```text
React screens
   | Tauri invoke / events
   v
Rust command boundary
   +-- SQLite repository
   +-- Git CLI + isolated worktrees
   +-- Agent adapter + supervised child process
   +-- App event stream
```

## Safety invariants

1. No mandatory cloud service, account, or telemetry.
2. Repository paths are canonicalized and checked before use.
3. Git operations use fixed argument arrays; user text is never interpolated into a shell.
4. Launching an agent requires an explicit approval checkbox in ARENA; the approved run is recorded in the local approvals table.
5. Agent providers are selected from a built-in adapter allowlist. The executable must be present on PATH. Codex, Claude, and OpenCode use separate documented non-interactive invocations; push/publish restrictions are applied where the provider exposes a supported rule mechanism.
6. Each agent run receives a dedicated Git worktree and branch. This isolates Git changes, not OS permissions; provider-specific sandboxing must be enabled separately.
7. Agent output is treated as untrusted text and is not rendered as HTML.
8. Stopping a run terminates the supervised child process; process-tree termination is platform-dependent and remains a hardening item.
9. Local database and worktree paths are stored under the OS-specific application data directory.

## Agent adapter contract

An adapter declares a stable provider ID, executable name, availability check, and argument builder. The MVP supports:
- Codex CLI: `codex exec --approve-for-me <prompt>` (current documented approval-review mode with the workspace-write sandbox)
- Claude Code: `claude --print <prompt>`
- OpenCode: `opencode run <prompt>`

CLI behavior can change between provider releases. The adapter contract is isolated so argument changes do not leak into UI or persistence code.

## Deferred capabilities

Interactive PTY sessions, per-tool permission prompts, automatic repository test-plan execution, remote collaboration, and cloud sync remain outside this release slice. A user-approved agent launch authorizes the selected CLI to work inside its dedicated worktree; inspect changes before merging. The UI must not imply deferred capabilities are complete.
