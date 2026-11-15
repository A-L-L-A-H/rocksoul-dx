# ROCKSOUL System Canon

**Canon version:** 0.3.0  
**Status:** Working canon — review required before product-wide lock  
**Last reviewed:** 2026-11-15  
**Product:** ROCKSOUL DX  
**Core line:** KEEP THE THREAD. JUST DO!T. LEVEL UP!!

> Preserve what matters. Be honest about what is known. Make something real.

## 1. Purpose and scope

This document defines the proposed system vocabulary, conceptual entities, knowledge boundaries, and behavioral contracts of ROCKSOUL.

It is deliberately separate from:
- the product narrative and roadmap;
- the implemented application architecture;
- the historical creative/story canon;
- the technical database schema.

A term appearing here does not prove that it was part of the original ROCKSOUL history. Each term has an explicit status.

ROCKSOUL is the broader identity and philosophy: a living creation system for observing, understanding, expressing, and building. ROCKSOUL DX is its current desktop expression, focused on a local-first command center for independent developers and AI-assisted software work. The current DX application is not yet a general-purpose life journal, personal knowledge OS, or universal memory system.

## 2. Canon status vocabulary

| Status | Meaning |
| --- | --- |
| HISTORICAL | Exact wording or name appears in available prior project context or repository material |
| USER-DIRECTION | A direction or phrase explicitly expressed by the owner |
| IMPLEMENTED | Exists in the inspected repository branch |
| PROPOSED | A semantic or product definition proposed for consistency |
| UNVERIFIED | Name or reference exists, but original meaning, spelling, relationship, or intended status needs source review |
| DEFERRED | Deliberately not part of the current implementation scope |
| SUPERSEDED | Replaced by a later explicit decision |

Do not silently promote PROPOSED or UNVERIFIED material to HISTORICAL or USER-DIRECTION.

## 3. Identity and governing principles

### 3.1 ROCKSOUL

**Status:** HISTORICAL name; PROPOSED system definition.

ROCKSOUL is a living creation system: a coherent philosophy, vocabulary, and set of instruments that helps a human preserve meaningful context, understand what is happening, express ideas, and build real things.

ROCKSOUL is not:
- an operating-system kernel;
- a claim that software can explain the whole of human life;
- a replacement for human judgment;
- a spiritual authority;
- a productivity score or a measure of human worth.

### 3.2 ROCKSOUL DX

**Status:** USER-DIRECTION / IMPLEMENTED product name.

ROCKSOUL DX is the desktop product currently being developed. Its implemented scope is a local-first developer command center for projects, issues, local repositories, AI CLI agents, isolated Git worktrees, execution history, and review handoff.

The wider ROCKSOUL philosophy may guide future capabilities, but those capabilities must not be described as implemented until they exist and are tested.

### 3.3 KEEP THE THREAD

**Status:** USER-DIRECTION.

Continuity means retaining enough context to understand and resume a journey. It does not mean every task must be completed, every idea must become a project, or every old belief must remain unchanged.

A thread may be paused, corrected, redirected, or deliberately ended. A useful system makes that history understandable.

### 3.4 JUST DO!T

**Status:** USER-DIRECTION phrase; PROPOSED product interpretation.

A call to move from intention to deliberate action. It does not authorize the software or an AI agent to bypass consent, safety controls, or explicit approvals.

### 3.5 LEVEL UP

**Status:** USER-DIRECTION phrase; PROPOSED product interpretation.

Learning, improving craft, increasing capability, and developing better judgment. It is not a score of personal worth, faith, morality, or spiritual status.

### 3.6 PRESERVE WHAT MATTERS

**Status:** PROPOSED governing principle.

Preserve useful context, sources, decisions, changes, mistakes, and creations. Do not interpret this as a requirement to retain everything forever. The owner controls retention, export, correction, and deletion.

### 3.7 NATURAL, SO YOUR LIFE MAY BECOME SUPERNATURAL

**Status:** USER-DIRECTION phrase.

Treat this as a human life principle and creative motto, not a technical promise or supernatural claim. ROCKSOUL must not claim to create miracles, reveal divine intent, or identify an event as a message from Allah.

## 4. Core vocabulary

The six terms below are the recommended core language. Their definitions are PROPOSED unless explicitly marked otherwise.

### 4.1 THE SIGNAL

Something that attracts attention and may deserve exploration: an idea, event, question, problem, feeling, observation, inspiration, or unexpected detail.

A Signal is an attention object, not automatically a fact, task, insight, or instruction.

### 4.2 THE WITNESS

The human who experiences, observes, reads, hears, interprets, or records something.

A Witness has a perspective and limitations. Firsthand experience matters, but it does not grant complete knowledge of causes or meaning.

### 4.3 THE TRACE

A revisit-able record or artifact left by an experience or process: note, source, document, image, recording, conversation, decision, revision, code change, commit, test result, or creation.

A Trace proves that a record exists. It does not automatically prove that every statement inside it is true.

### 4.4 THE SOURCE

The origin or reference from which information or an artifact was obtained. A Source may be a person, publication, URL, file, dataset, repository, recording, or direct observation.

Store source identity and retrieval context where possible. A Source can be incomplete, biased, stale, or wrong.

### 4.5 THE CONSTELLATION

A set of explicit relationships among Signals, Witness Records, Traces, Sources, ideas, projects, and Creations.

A relationship must have a type and provenance. Suggested links are hypotheses until a human accepts them or a defined verification process supports them. Similarity is not causation.

### 4.6 THE UNKNOWN

A valid state for something not known, not checked, insufficiently supported, contradictory, or currently impossible to conclude.

Unknown is not a system failure. Do not fill it with invented certainty.

## 5. Supporting entities

| Entity | Definition | Boundary |
| --- | --- | --- |
| Witness Record | A record of what a Witness reports experiencing or observing | Not proof of an external interpretation |
| Memory | A recollection or retained representation of past experience | May be incomplete or revised |
| Source Record | Metadata and reference to an information origin | Does not guarantee source quality |
| Evidence Item | Material relevant to evaluating a claim | Relevance and strength must be assessed |
| Claim | A proposition that can be examined | Must not be confused with its supporting evidence |
| Interpretation | Meaning assigned to observations or records | Belongs to its author and context |
| Hypothesis | A proposed explanation or relationship to test | Not a conclusion |
| Creation | An artifact produced through human or assisted work | Must retain authorship and lineage |
| Return Point | A compact, navigable context for resuming a thread | A prompt for orientation, not an instruction |
| Continuity | The ability to preserve and recover meaningful context over time | Does not require uninterrupted activity |
| Event | A timestamped occurrence in the system | Not every event is meaningful or permanent |

**Important distinction:** Witness is a human role; Witness Record is a data object. Signal is an attention object; Event is a recorded occurrence. Trace is an artifact or record; Source is where information originated.

## 6. Information kinds and epistemic states

Do not store all human statements under a generic “memory” or “fact” label.

### 6.1 Information kind

Recommended kinds:
- REAL-WORLD EVENT — an event reported as having occurred in the external world;
- FIRSTHAND OBSERVATION — what the Witness directly saw, heard, or experienced;
- RECOLLECTION — a memory of a past event;
- DREAM — an experience during sleep;
- SOURCE MATERIAL — material obtained from a document, publication, dataset, or other origin;
- INTERPRETATION — a meaning assigned to an experience or source;
- HYPOTHESIS — a proposed explanation to examine;
- COINCIDENCE — a perceived coincidence or parallel without an established causal relationship;
- JOKE / HUMOR — content intended as humor;
- FICTION / CREATIVE — intentionally invented narrative or artistic material;
- AI-GENERATED — content generated by an AI system;
- UNKNOWN — kind or origin has not yet been established.

These are categories of information, not a truth ranking. A dream can be a real experience of dreaming without its contents being a verified external event.

### 6.2 Assessment state

Recommended assessment states:
- UNASSESSED — not yet reviewed;
- SUPPORTED — supported by identified evidence;
- CONTRADICTED — relevant evidence conflicts with the claim;
- VERIFIED — checked against explicit criteria appropriate to the claim;
- DISPUTED — credible disagreement or conflicting evidence remains;
- UNRESOLVED — available material does not justify a conclusion;
- RETRACTED — the author or responsible reviewer withdrew the claim.

Do not use VERIFIED as a universal label without recording what was checked, by whom or by what process, when, and against which criteria.

### 6.3 Provenance requirements

For important claims or summaries, preserve where available:
- origin/source reference;
- author or reporting perspective;
- observed/created/recorded time, if known;
- capture time;
- information kind;
- assessment state;
- confidence or limitations, when meaningful;
- transformations or summaries made by AI;
- human edits and approvals.

Never invent missing dates, sources, authors, or certainty.

## 7. System lifecycle

A useful conceptual cycle is:

SIGNAL → WITNESS → TRACE → CONSTELLATION → UNDERSTANDING / CREATION → RETURN

This is not a mandatory workflow or a one-way pipeline.

- A Signal can be captured without becoming a task.
- A Witness may choose not to record an experience.
- A Trace may exist without a reliable Source.
- A Constellation may contain tentative or rejected relationships.
- Understanding may remain unresolved.
- A Creation may produce new Signals and new questions.
- A Return Point may lead to resuming, revising, pausing, or closing a thread.
- The Unknown can exist at every stage.

Continuity is the thread across the cycle, not another mandatory stage.

## 8. Relationship model

Relationships should be typed, directional where appropriate, and traceable.

Candidate relationship types:
- captured_from;
- observed_by;
- occurred_during;
- references;
- supports;
- contradicts;
- derived_from;
- revises;
- related_to;
- part_of;
- created_from;
- supersedes;
- resumes;
- tested_by.

Avoid a generic “related” edge when a more precise relation is available. Do not infer causation from temporal order, similarity, co-occurrence, or semantic proximity.

Every AI-suggested edge should be marked as suggested until accepted. The owner must be able to accept, reject, edit, unlink, or delete it.

## 9. Operational activities

The human-facing activity model remains:

- REMEMBER — capture, preserve, retrieve;
- UNDERSTAND — search, compare, connect, investigate;
- EXPRESS — write, explain, narrate, communicate;
- BUILD — create, test, develop, ship.

These are activities, not separate ontological entities.

The identity vocabulary (Signal, Witness, Trace, Source, Constellation, Unknown) should not be forced into every button or screen. Ordinary product language should remain understandable.

## 10. Narrative canon boundary

Historical names and story material belong to a separate narrative layer. They are not automatically product features, agents, data entities, or UI sections.

Names retained for source verification:
- ROCKSOUL;
- BORN TO RUNNING;
- MYLUFT;
- HUMAN PEN / MANUSIA PULPEN;
- THE RIDDLE;
- GGS;
- Eclipse;
- Dylan;
- Walter-Whiter / WalterWhite (spelling variant unresolved);
- MuthenRossi;
- IsRockFeel;
- Baby-Doll;
- MOH571;
- The Batteries;
- NPD Team;
- AngelWithShootgun;
- MoonWitness.

Do not invent a role, relationship, chronology, or canonical spelling for these names without their original source. Preserve variants as variants until reviewed.

MoonWitness is a separate public-facing product and narrative/research body. ROCKSOUL DX may reference its material through explicit sources or imports, but must not collapse the two products into one identity.

## 11. Research vocabulary: BASS-HUNTER, RGBL, SRGBL

BASS-HUNTER has appeared with the expansion “Blessings, Answers, Signs & Science.” Its exact operational status remains to be verified against original material.

A cautious candidate interpretation:
- Blessings: gratitude or personally meaningful good;
- Answers: answers found, with sources and limits;
- Signs: observations worth examining, not automatic proof of divine communication;
- Science: methods, evidence, measurement, and testing.

Do not treat this framework as a scientific method by itself or as a way to prove supernatural causation.

RGBL and SRGBL are retained as UNVERIFIED terms. Do not expand them until original source material is located.

## 12. AI and agent contract

AI is a capable assistant and tool operator under human-defined permissions. It is not the owner, author of the user's life, or a spiritual authority.

AI may:
- retrieve and summarize relevant traces;
- identify possible connections and contradictions;
- propose questions and next actions;
- compare sources;
- draft, code, research, test, and organize within approved scope;
- explain uncertainty and limitations;
- prepare a Return Point.

AI must:
- distinguish retrieved facts from generated suggestions;
- retain source references for material claims;
- label inferred relationships as suggestions;
- disclose missing context and failed operations;
- respect permission boundaries;
- stop when approval is required or revoked;
- preserve a reviewable action history.

AI must not:
- fabricate memories, events, sources, tests, or completed actions;
- silently convert interpretations or hypotheses into facts;
- claim to know Allah's will, divine messages, or the spiritual status of a person;
- score a person's worth, faith, or moral value;
- perform destructive, external, publishing, or repository-changing actions outside the granted scope;
- hide failed commands or partial results;
- use manipulative streaks, shame, or dependency loops.

## 13. Human agency and action semantics

“JUST DO!T” means reduce friction between intention and execution, not remove human consent.

Actions should be classified:
- READ — inspect data or files;
- PROPOSE — prepare a suggested change or plan;
- WRITE-LOCAL — modify local project data or working files;
- EXECUTE — run a process or tool;
- EXTERNAL — send data outside the machine or account;
- DESTRUCTIVE — delete, overwrite, publish, merge, push, or otherwise create difficult-to-reverse effects.

Approval requirements must be proportional to risk. A previously granted approval must be scoped, time-bounded where appropriate, and revocable. Agent worktree separation is not equivalent to an operating-system sandbox.

## 14. Privacy, ownership, and continuity

The owner must be able to:
- inspect stored data;
- correct records and metadata;
- delete selected records;
- export data in documented formats;
- create and restore backups;
- see when AI or external providers are involved;
- understand what data leaves the device.

“Local-first” must be described accurately. Local application storage does not guarantee offline AI if a selected CLI or provider contacts a remote service.

## 15. Visual and interaction philosophy

**THE NOISE × THE SILENCE** is a proposed expression principle:
- THE NOISE: experimentation, creative energy, expressive work, bold visual language;
- THE SILENCE: focus, reading, reflection, review, and return.

Do not apply grunge textures indiscriminately. Visual intensity should follow the task. Motion must communicate state or support orientation, not merely decorate.

Current implemented workspace vocabulary in the repository:
- DECK;
- PIT;
- ARENA;
- GIT;
- WAR ROOM;
- NOISE.

Do not rename these or introduce new top-level sections without a deliberate product decision.

## 16. Current implementation boundary

At the inspected feature branch, ROCKSOUL DX implements a developer command center using Tauri 2, React 19, Vite 7, JavaScript ESM, Rust, SQLite/rusqlite, Zustand, Tailwind CSS, Git CLI, and local AI CLI adapters for Codex, Claude Code, and OpenCode.

This is the observed implementation stack, not a claim that every dependency is the final long-term technology choice. Tauri is the only technology explicitly identified by the owner as selected in the latest architecture discussion. Any future technology decision must be recorded separately with rationale and evidence.

The following wider concepts are not yet implemented as a general system:
- universal personal memory;
- full provenance/epistemic graph;
- semantic or vector memory search;
- general-purpose narrative canon manager;
- universal local/cloud model router;
- complete OS-level agent sandbox;
- multi-device sync.

## 17. Open canon review checklist

- [ ] Verify original source and meaning of BORN TO RUNNING.
- [ ] Verify original context of MYLUFT, THE RIDDLE, GGS, Eclipse, Dylan, and other narrative names.
- [ ] Resolve Walter-Whiter / WalterWhite spelling and context.
- [ ] Locate original definitions for RGBL and SRGBL.
- [ ] Verify the original BASS-HUNTER formulation and intended method.
- [ ] Reconcile older ROCKSOUL vocabulary with the current DECK/PIT/ARENA/GIT/WAR ROOM/NOISE implementation.
- [ ] Decide whether THE SIGNAL, THE WITNESS, THE TRACE, THE CONSTELLATION, and THE UNKNOWN become formal user-facing terms or remain internal system language.
- [ ] Review the canon against source files, repository history, and original creative artifacts before marking it LOCKED.

## 18. Change policy

Changes to core definitions require:
1. a source or explicit owner decision;
2. a status update;
3. a note explaining what changed and why;
4. a compatibility review against product language, data model, and UI.

Do not silently rewrite historical meaning to fit current software architecture.

---

**ROCKSOUL: KEEP THE THREAD. JUST DO!T. LEVEL UP!!**  
**Make tools. Break rules. Ship chaos.**  
**Your machine. Your crew. Your rules.**
