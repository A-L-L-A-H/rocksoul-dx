# ROCKSOUL DX — Master Product Narrative

**Narrative version:** 0.3.0  
**Status:** Revised master direction — not yet product-wide locked  
**Last reviewed:** 2026-11-15  
**Repository:** A-L-L-A-H/rocksoul-dx  
**Core line:** KEEP THE THREAD. JUST DO!T. LEVEL UP!!

## 1. The idea

ROCKSOUL is a living creation system.

It begins with a simple truth: humans are always in motion. We notice things, experience things, make mistakes, learn, change our minds, create, abandon, return, and begin again. The meaning of a journey is rarely contained in one task, one note, one repository, or one moment.

ROCKSOUL exists to help preserve what matters from that movement and turn it into something useful and real.

It is not another generic productivity dashboard. It is not a second GitHub. It is not an AI chatbot with a punk skin. It is not an autonomous machine that owns the user's decisions.

ROCKSOUL is a system of instruments for people who want to turn chaos into creation while keeping control of their work, tools, context, and choices.

## 2. The three-part promise

### KEEP THE THREAD

Keep the context that makes work understandable:
- why the work began;
- what has happened;
- which decisions were made;
- what changed;
- what remains uncertain;
- where the next useful return point is.

Continuity is not an obligation to finish everything. It is the ability to return without losing the thread.

### JUST DO!T

Move from intention to deliberate action. Make it easier to start, experiment, build, test, and ship.

The exclamation mark is energy, not permission bypass. Human approval, safety boundaries, and explicit scope remain essential.

### LEVEL UP

Improve through real work: learn, test, revise, build skill, and develop better judgment. Do not turn growth into a moral score, a faith score, or a manipulative streak.

## 3. The wider ROCKSOUL identity

ROCKSOUL is the broader philosophy and system language:
- THE SIGNAL — what catches attention;
- THE WITNESS — the human who experiences or observes;
- THE TRACE — what can be revisited;
- THE SOURCE — where information came from;
- THE CONSTELLATION — relationships worth exploring;
- THE UNKNOWN — what is not yet known;
- PRESERVE WHAT MATTERS — the governing principle.

These definitions are formalized as a working proposal in [ROCKSOUL-SYSTEM-CANON.md](ROCKSOUL-SYSTEM-CANON.md). They must not be presented as fully verified historical definitions until their original sources have been checked.

The conceptual cycle is:

SIGNAL → WITNESS → TRACE → CONSTELLATION → UNDERSTANDING / CREATION → RETURN

It is non-linear. Not every Signal becomes a task. Not every Trace becomes evidence. Not every connection is true. Not every question needs an answer.

## 4. What ROCKSOUL DX is

ROCKSOUL DX is the current desktop product expression of the wider ROCKSOUL direction.

Its concrete product promise today:

**A local-first desktop command center for independent developers and AI-assisted software work — plan the work, coordinate local agents, inspect their changes, validate results, and decide what ships.**

ROCKSOUL DX brings the operational pieces of software creation into one focused desktop environment:
- project and milestone planning;
- issue and task tracking;
- local Git repository registration and inspection;
- AI CLI agent discovery and controlled execution;
- isolated Git worktrees for agent runs;
- live output and execution history;
- review handoff and human-controlled shipping;
- local operational event history.

It coordinates tools. It does not replace Git, remote repository hosting, model providers, or the developer's judgment.

### Product boundary — important

The wider ROCKSOUL identity may eventually support broader creative and personal continuity workflows. The current ROCKSOUL DX implementation is developer-focused.

Do not claim that universal personal memory, dream journaling, a complete knowledge graph, full semantic retrieval, a universal AI router, or a complete OS-level sandbox already exists. Those are not part of the verified current implementation.

## 5. The experience

The current workspace vocabulary is deliberately concrete:

| Workspace | Product responsibility |
| --- | --- |
| DECK | Operational overview: what is active, blocked, running, and awaiting review |
| PIT | Issues and tasks: the work that needs to happen |
| ARENA | Agent runs: select a provider, approve a mission, observe output, inspect the result |
| GIT | Local repository registry and read-only repository inspection |
| WAR ROOM | Projects, milestones, target dates, and progress |
| NOISE | Local event history and operational traces |

The names should feel like one world, but each workspace must have a distinct job. Do not create extra screens merely to make the product sound bigger.

### Return experience

The user's return to a project should be supported by concrete context:
- last known state;
- current issue and milestone;
- linked repository and branch;
- recent agent run and its exit status;
- changes waiting for review;
- recent events;
- known blockers and next human decision.

A future continuity layer may expand this into richer Return Points, source lineage, temporal memory, and cross-project relationships. Keep those future capabilities clearly marked until implemented.

## 6. The human and the machine

The human is the owner, author, reviewer, and final decision-maker.

ROCKSOUL should reduce repetitive coordination and make complex work easier to inspect. AI agents can plan, research, implement, and test within a defined scope. They cannot be trusted merely because their output is fluent or their process is called autonomous.

The operating rule is:

**AI can do the work it has been explicitly authorized to do. Humans decide what is accepted, merged, published, or discarded.**

Agent output is untrusted until reviewed. A successful process exit is not proof that the requested work is correct. A Git worktree isolates source-control changes; it is not an operating-system security sandbox.

## 7. Product principles

1. LOCAL-FIRST — keep core operational data on the user's machine; disclose when provider CLIs contact external services.
2. HUMAN-CONTROLLED — approvals, scope, cancellation, review, and release remain explicit.
3. TRACEABLE — preserve the history of work and the origin of important claims.
4. REVERSIBLE WHERE POSSIBLE — retain worktrees and avoid automatic destructive actions.
5. PROVIDER-AGNOSTIC IN DIRECTION — avoid coupling the product identity to one model vendor.
6. TOOL-ORIENTED — integrate with the tools developers already use rather than replacing them without reason.
7. HONEST ABOUT STATUS — distinguish configured, implemented, tested, verified, and released.
8. USEFUL WITHOUT AI — core task, project, repository, and history workflows must remain useful when agents are unavailable.
9. EXPRESSIVE BUT USABLE — strong identity must not compromise readability, accessibility, or focus.
10. NO MANIPULATION — no guilt-driven engagement mechanics or artificial productivity pressure.

## 8. Visual and interaction DNA

**THE NOISE × THE SILENCE**

THE NOISE is expressive creation: punk energy, brutalist editorial composition, zine/collage influences, raw marks, strong typography, and deliberate visual impact.

THE SILENCE is operational clarity: calm reading surfaces, restrained motion, precise hierarchy, and space to inspect a result.

They are two atmospheres of one product, not unrelated themes.

Visual rules:
- no generic admin-template appearance;
- no decorative HUD clutter;
- no neon cyberpunk by default;
- no constant motion;
- no unreadable typography in the name of attitude;
- no grunge texture on every surface;
- each workspace should express its job;
- motion must communicate state, transition, or feedback.

Existing product language:
- MAKE TOOLS. BREAK RULES. SHIP CHAOS.
- YOUR MACHINE. YOUR CREW. YOUR RULES.
- LOOK LIKE A RIOT. WORK LIKE A MACHINE.
- CREATE NEW CHAOS.

The life principle “NATURAL, SO YOUR LIFE MAY BECOME SUPERNATURAL” is a personal and creative motto, not a product capability claim. ROCKSOUL must not claim to reveal divine intent, manufacture miracles, or evaluate spiritual status.

## 9. Technology: observed implementation vs future decisions

### 9.1 Observed in the current feature branch

The repository currently contains:
- Tauri 2 desktop shell;
- React 19 and Vite 7;
- JavaScript ESM;
- Rust native commands;
- SQLite through rusqlite, with WAL mode;
- Zustand state management;
- Tailwind CSS and a custom style system;
- Git CLI integration;
- Codex CLI, Claude Code CLI, and OpenCode CLI adapters;
- Vitest frontend tests and Rust unit tests;
- GitHub Actions configuration for frontend checks, Rust tests, and desktop packaging.

This is a factual description of the inspected branch, not proof that every choice is permanently locked.

### 9.2 Technology direction

Tauri is the only technology the owner explicitly identified as selected in the latest architecture discussion. Existing React/Vite/Rust/SQLite choices are already present in the implementation and should be evaluated rather than casually replaced.

Future evaluation areas:
- schema evolution and migrations;
- full-text and semantic search;
- source/provenance model;
- agent process isolation and permission boundaries;
- model provider abstraction;
- local model support and hardware-aware routing;
- backup/export/restore;
- observability and action audit;
- Windows-first installer and process lifecycle.

Do not add a graph database, vector database, cloud sync, Kubernetes, or a microservice fleet merely for novelty. Add complexity only when a measured product need justifies it.

## 10. What success looks like

ROCKSOUL DX succeeds when a developer can:
- see the real state of work;
- turn an issue into an approved agent mission;
- understand where the agent worked;
- observe its output;
- stop a run when needed;
- inspect the resulting branch and diff;
- validate the work;
- decide whether to merge or discard;
- return later and understand what happened.

A release succeeds only when its claimed platforms have reproducible builds, green checks, clean-machine smoke tests, and documented limitations.

A wider ROCKSOUL system succeeds when it helps the human understand and continue meaningful work without making the human dependent on the application.

## 11. Product status honesty

At the time of this document:
- the M1–M5 implementation is on feat/riot-dx-m1-m5;
- PR #1 is open against main;
- the feature branch contains the implementation and release documentation;
- the latest observed workflow run for the PR head ended in startup_failure before any jobs were created;
- no green CI result is available from that run;
- pnpm-lock.yaml and Cargo.lock are absent from the inspected branch;
- clean-machine native installer tests have not been verified;
- signing/notarization and release distribution are outstanding.

Therefore the product is an implemented development slice under review, not a verified production release.

See [ROADMAP.md](ROADMAP.md), [RELEASE.md](RELEASE.md), [SECURITY.md](SECURITY.md), and [AUDIT-2026-11-15.md](AUDIT-2026-11-15.md).

## 12. Closing statement

ROCKSOUL is for people who are still becoming.

Keep the thread when the context matters.  
Just do the work that is worth doing.  
Level up through experience, reflection, and craft.  
Preserve what matters.  
Be honest about what is known.  
Make something real.

**KEEP THE THREAD. JUST DO!T. LEVEL UP!!**

**ROCKSOUL DX — YOUR MACHINE. YOUR CREW. YOUR RULES.**
