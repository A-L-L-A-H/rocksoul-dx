# ROCKSOUL - DX

**KEEP THE THREAD. JUST DO!T. LEVEL UP!!**

**Make tools. Break rules. Ship chaos.**

ROCKSOUL - DX is a local-first desktop command center for independent developers and AI-assisted software teams. It coordinates issues, projects, local Git repositories, AI CLI agents, isolated worktrees, and execution history in one application.

> Your machine. Your crew. Your rules.

## Product promise

Turn development chaos into coordinated, executable work. Plan the work, assign a local agent, inspect its isolated changes, validate the result, and decide what ships. ROCKSOUL does not require a ROCKSOUL cloud account and does not replace Git or remote repository hosting.

ROCKSOUL is the wider living creation-system identity. ROCKSOUL DX is its current developer-focused desktop product. The wider philosophy must not be mistaken for features that are not yet implemented in DX.

## Master direction

- [ROCKSOUL System Canon](docs/ROCKSOUL-SYSTEM-CANON.md) — terminology, provenance, epistemic boundaries, narrative canon, and AI/human contracts.
- [ROCKSOUL DX Master Product Narrative](docs/ROCKSOUL-DX-MASTER-PRODUCT-NARRATIVE.md) — product promise, scope, workspace model, design DNA, and success criteria.
- [Repository Audit — 2026-11-15](docs/AUDIT-2026-11-15.md) — current findings, risk register, and release decision.

## Workspace

| Area | Responsibility |
| --- | --- |
| DECK | At-a-glance operational status |
| PIT | Local issue and task management |
| ARENA | AI CLI adapters, isolated runs, output, review handoff |
| GIT | Local repository registry and read-only Git inspection |
| WAR ROOM | Projects, milestones, target dates, and progress tracking |
| NOISE | Append-only activity history |

## Technology

- **Desktop:** Tauri 2
- **Frontend:** React 19, Vite 7, JavaScript ESM
- **Styling:** Tailwind CSS + custom ROCKSOUL design system
- **State:** Zustand
- **Native core:** Rust
- **Storage:** SQLite via rusqlite, WAL mode
- **Git:** system Git CLI
- **Agent adapters:** Codex CLI, Claude Code CLI, OpenCode CLI
- **Tests:** Vitest and Rust unit tests
- **Packaging:** Tauri bundler for Windows, macOS, and Linux

This is the observed implementation stack on the feature branch, not a claim that every dependency is permanently locked as the long-term architecture.

## Requirements

- Node.js 20.19+ or 22.12+
- pnpm 9+
- Rust stable and the platform prerequisites for Tauri 2
- Git on PATH
- Optional agent CLIs: codex, claude, and/or opencode

## Run

```bash
pnpm install
pnpm dev
```

Native desktop development:

```bash
pnpm install
pnpm icons
pnpm tauri dev
```

Build installers for the current platform:

```bash
pnpm build
pnpm icons
pnpm tauri build
```

## Agent execution model

1. A user explicitly approves a run in ARENA.
2. Project plans and milestone status remain in the local database.
3. ROCKSOUL creates a dedicated Git branch and worktree for that run.
4. The selected locally installed CLI is launched with a fixed argument list; the prompt is passed as one argument, never interpolated into a shell command. Codex uses its documented `--approve-for-me` mode and workspace-write sandbox.
5. Standard output and standard error are streamed into the application.
6. A zero exit code moves a linked issue to review; a non-zero exit moves it to blocked. A stop request returns it to open.
7. Worktrees are retained for human inspection. ROCKSOUL does not merge or push an agent branch automatically.

Agent CLIs may contact their own configured AI services. Local-first means ROCKSOUL project and operational data are stored locally; it does not mean every configured model provider works offline.

## Data and safety

- SQLite is stored under the OS-specific application data directory.
- No mandatory ROCKSOUL server, cloud account, or telemetry.
- No general arbitrary-shell command endpoint is exposed to the frontend.
- Agent work is isolated in a dedicated Git worktree for source-control separation, not as an OS sandbox. Unless the selected provider CLI supplies and enables its own sandbox, it may retain the current user's filesystem, process, and network permissions.
- Starting an agent requires an explicit in-app approval and is recorded in the local approvals table.
- Review agent changes before merging or applying them to your primary checkout.
- Do not put credentials, tokens, private keys, or secrets in agent prompts.

## Project status

The M1–M5 implementation is available on the feature branch and under review. It is **not yet a verified production release**. The latest observed PR-triggered workflow run for the implementation head before these documentation-only commits (run ID `43657888639`) ended with `startup_failure` before any jobs were created; this is an infrastructure failure, not a test result. The documentation commits have not yet produced a new PR-triggered workflow result. Dependency lockfiles are not committed, and native installer smoke tests remain outstanding.

See [docs/ROADMAP.md](docs/ROADMAP.md), [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/SECURITY.md](docs/SECURITY.md), [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md), [docs/RELEASE.md](docs/RELEASE.md), and the [repository audit](docs/AUDIT-2026-11-15.md).

**Do not merge or release until the mandatory gates in the release runbook have evidence.**
