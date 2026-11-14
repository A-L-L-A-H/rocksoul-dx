# Development

## Requirements

- Node.js 20.19+ or 22.12+
- pnpm 9+
- Rust stable and the host prerequisites for Tauri 2
- Git on PATH
- Optional: Codex CLI, Claude Code CLI, and/or OpenCode CLI

## Commands

```bash
pnpm install
pnpm icons        # Generate platform icons from the source SVG
pnpm dev          # Browser preview
pnpm build        # Production frontend bundle
pnpm test         # Frontend unit tests
pnpm lint         # ESLint
pnpm tauri dev    # Native desktop development
pnpm tauri build  # Package native installers
```

## Windows

Install the Microsoft C++ Build Tools and WebView2 runtime prerequisites documented by Tauri. Run commands from PowerShell or Windows Terminal.

## Database

The SQLite database is created under Tauri's OS-specific app-data directory. Schema is maintained in `src-tauri/migrations`. Migrations must be additive and safe to run more than once.

## Agent prerequisites

Install a supported agent CLI and ensure its native executable is available on PATH. On Windows, the initial adapter only launches native executables; npm .cmd/.bat shims are intentionally not treated as launchable until safe process-tree supervision is available. Agent worktrees are retained for review; clean them up through Git after merging or discarding their changes.
