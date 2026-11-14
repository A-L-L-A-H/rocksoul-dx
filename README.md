# ROCKSOUL - DX

**Make tools. Break rules. Ship chaos.**

ROCKSOUL - DX is a local-first development command center for humans and AI agents. It brings work management, repository operations, agent execution, planning, and operational history into one desktop workspace.

> Your machine. Your crew. Your rules.

## Product promise

Turn development chaos into coordinated, executable work. Manage tasks and repositories, run AI coding agents in isolated worktrees, inspect results, validate changes, and retain an auditable local history — without requiring a cloud account.

## Planned delivery

| Milestone | Scope |
| --- | --- |
| M1 — RIOT SHELL | Tauri 2, React/Vite, visual system, navigation, Deck |
| M2 — LOCAL CORE | SQLite, workspace/project/repository registry, PIT, GIT |
| M3 — AGENT ARENA | Agent adapters, process supervision, PTY, isolated worktrees |
| M4 — AUTONOMOUS DX | Task handoff, validation, review gates, event history |
| M5 — SHIP & HARDEN | Packaging, migrations, security, tests, docs, CI |

## Technology

- **Desktop:** Tauri 2
- **Frontend:** React, Vite, JavaScript (ESM), Tailwind CSS
- **Native core:** Rust, Tokio
- **Storage:** SQLite (local, WAL mode)
- **Git:** system Git CLI
- **Terminal:** xterm.js + native PTY
- **Testing:** Vitest + Rust tests + Playwright/Tauri smoke checks where available

## Development

Prerequisites: Node.js LTS, pnpm, Rust stable, the platform dependencies required by Tauri 2, and Git.

```bash
pnpm install
pnpm tauri dev
```

Frontend-only preview:

```bash
pnpm dev
```

## Safety defaults

- No mandatory cloud service or remote telemetry.
- Shell execution is explicit and scoped to a selected workspace/repository.
- Destructive commands and agent actions that modify Git state require a clear user-controlled approval boundary.
- Agent runs use isolated Git worktrees where possible.
- Secrets are never written to task descriptions, event payloads, or logs intentionally.

## Project status

Bootstrap repository. The implementation is being delivered in milestones M1–M5; see `docs/ROADMAP.md` and `docs/ARCHITECTURE.md` for the working contract.
