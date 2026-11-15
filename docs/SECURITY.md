# Security Notes

- The desktop app is local-first and does not send project contents to a ROCKSOUL cloud service.
- Selecting an AI provider may cause that provider's CLI to communicate with its own configured service; users are responsible for the provider account and settings.
- Agent execution requires an explicit approval checkbox and uses an allowlisted executable (Codex, Claude Code, or OpenCode). The approval authorizes launching that CLI; it does not grant OS-level isolation.
- The approval record stores the selected provider and isolated worktree scope in local SQLite.
- Agents operate in isolated Git worktrees. Codex uses its workspace-write approval mode; Claude and OpenCode adapters deny common push/publish commands. These tool-level restrictions are defense-in-depth, not a complete OS sandbox. Review changes before merging or applying them to the primary checkout.
- Git commands are invoked with argument arrays, not through a shell.
- Repository paths are canonicalized and validated against the registered repository record.
- Agent prompts and output are persisted locally as task/run history. Avoid placing passwords, tokens, private keys, or other secrets in prompts.
- On startup, any run left in `running` or `stopping` state by an earlier shutdown is marked `interrupted`; its active worktree is retained for inspection and any linked issue is returned to `open`. Recovery is idempotent and does not delete agent work.
- The application does not implement a general arbitrary-shell endpoint in this MVP.
- On Windows, only directly executable agent binaries are treated as available; .cmd/.bat wrappers are not launched because process-tree cancellation and shell argument escaping are not yet implemented.
- Tauri capabilities are minimal; add permissions only when a concrete feature requires them.
- Do not expose the local SQLite database or app-data directory through an unauthenticated network service.
