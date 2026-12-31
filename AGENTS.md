# Working on EmuWeave

Independent emulator save continuity for Windows 11, SteamOS and Linux. Prioritize data integrity, correctness, reliability, recoverability, maintainability, usability, performance, feature expansion and visual polish in that order.

## Resume before editing

1. Read this file, [STATUS](docs/STATUS.md) and [ROADMAP](docs/ROADMAP.md). Open the active milestone linked there. At a completed boundary, follow the requested next milestone and its first unchecked task.
2. Consult relevant [product requirements](PROJECT_PLAN.md), [architecture](docs/ARCHITECTURE.md) and applicable decision records for [workspace](docs/decisions/ADR-001.md), [revisions](docs/decisions/ADR-002.md), [recovery](docs/decisions/ADR-003.md) and [transport](docs/decisions/ADR-004.md). Load only relevant context.
3. Run `git status --short --branch` and `git log -5 --oneline`. Inspect affected code, tests and existing changes. Reconcile completed work and next task before resuming. Preserve user edits.
4. Current user goals and applicable safety constraints govern. Code and executed tests establish behavior, accepted ADRs explain design, the plan defines requirements, milestone files track work and STATUS summarizes it. Correct stale docs. Never rely on conversation memory.

## Working agreement

- Check for local working preferences in the ignored `AGENTS.local.md` if present. Never publish local notes, personal data, access credentials or configuration. Keep UI bundles, diagnostics and examples free of secrets.
- Keep changes incremental and explain significant tradeoffs. Use one agent by default. Require approval for delegation or external AI services. Report actual verification and respect milestone boundaries.
- Review the outgoing commit range, file contents and author metadata before any authorized push. Push only the reviewed branch. Never publish local archives, all refs, or tags by default.

## Authority and safety

Routine project edits, tests, isolated fixtures, needed user-level development tools and focused local commits are authorized. Use existing Git identity, never invent one. Inspect staged changes. No publication, remote creation, pushing, destructive Git actions, purchases, subscriptions, invasive OS changes, admin access or persistent services without explicit approval. Never force push. Leave unrelated projects alone. Keep SteamOS system partitions intact.

Require explicit permission before touching real saves, uploading personal data, connecting personal cloud accounts, changing Steam shortcuts/config, EmuDeck scripts or emulator installations, installing Decky, or deleting personal files. Never expose secrets or private information. M00 through M02 use synthetic files only. M02 Drive verification needs a dedicated test account and explicit authorization. No personal content in automated tests or Git.

- Never decide by timestamps alone. Preserve both versions on ambiguity. Missing files, unavailable storage and offline providers cannot authorize deletion. No automatic delete propagation or premature backup pruning.
- Validate paths, links, junctions, manifests, compatibility and group identity. Lock and revalidate inputs. Defer during play, active writes or instability. Treat shared cards as indivisible. Require inspectable plans, immutable history, verified independent backups, staged verified replacement, post-checks, durable recovery and transactional metadata. See [safety protocol](PROJECT_PLAN.md#safe-replacement-and-recovery).
- Never point independent sync engines at live files. No arbitrary shell strings, token logs, default telemetry or unauthenticated remote control. Never source proprietary content or transfer protected keys.

## Build and hand off

Use stable Rust 2024, small typed modules, explicit errors, deterministic policy separate from I/O, minimal dependencies and no fake commands. Verify current official docs before platform work or dependency choices. Add meaningful automated failure and regression tests. Use [setup and commands](docs/DEVELOPMENT.md), including

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
cargo run -p emuweave-cli -- doctor
cargo run -p emuweave-cli -- demo --dry-run
cargo run -p emuweave-cli -- demo
git diff --cached --check
```

Maintain stable checklist IDs. Check off only integrated, verified tasks. Update the active milestone and STATUS after substantial work and before interruption, compaction or session end. Record files, decisions, current and last tasks, commands, evidence, open failures, risks and exact next action. Update [tests](docs/TEST_MATRIX.md), [emulator evidence](docs/EMULATOR_SUPPORT.md), architecture and ADRs as appropriate. Create records for significant decisions only.

Before closing, review tasks, acceptance and known issues, run checks, separate simulations from hardware, document pending validation, update ROADMAP, STATUS and the milestone, inspect Git and identify the next entry point. Use Awaiting Verification if essential validation remains. Valid states are Not Started, Planning, In Progress, Blocked, Awaiting Verification and Complete.
