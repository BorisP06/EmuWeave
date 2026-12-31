# M06 — Personal reliability release

## Status

Not Started

## Objective

Prove real two-device reliability.

## Product requirements

[Product plan](../../PROJECT_PLAN.md) — Prove supported workflows reliable enough for personal use, with demonstrated recovery and honest limitations.

## Dependencies

M01–M05B + authorized hardware.

## Scope

Actual Steam Deck, Windows 11, Google Drive, supported emulators, desktop, CLI, Gaming Mode and Decky. Include packaging and technical review.

## Out of scope

Unattended use of valuable originals, unsupported compatibility promises and public release.

## Proposed implementation

Move from synthetic tests to explicitly authorized disposable copies. Preserve independent backups. Record versions, setup, before/after evidence and sanitized failures. Reproduce defects synthetically.

## Engineering tasks

- [ ] M06.01 Define authorized hardware matrix, isolated accounts or namespaces and recovery gates.
- [ ] M06.02 Validate Windows and SteamOS install, upgrade and uninstall without losing state.
- [ ] M06.03 Demonstrate bidirectional native progress through a real provider on supported emulators.
- [ ] M06.04 Exercise offline divergence, forced exit, suspend, restart and backup restoration.
- [ ] M06.05 Verify Gaming Mode and Decky with and without connected desktop clients.
- [ ] M06.06 Measure startup, idle CPU, memory, disk, network, hashing and battery use.
- [ ] M06.07 Fix critical failures, add regressions and review packaging and user documentation.
- [ ] M06.08 Write the comprehensive technical reference and present key findings to the maintainers.

## Relevant files and components

Hardware evidence in [test matrix](../TEST_MATRIX.md) and [emulator matrix](../EMULATOR_SUPPORT.md), proposed packaging files and `docs/TECHNICAL_DEEP_DIVE.md`.

## Data model

Evidence per OS, installation, emulator version, format, launch path and provider. Include recovery checkpoints and measured performance samples.

## Safety considerations

Require specific consent for accounts, device changes and disposable copies. Stop on unexplained differences. Verify independent recovery before expanding scope.

## Testing requirements

- [ ] M06.T01 Run Steam Deck to Windows and back, including offline conflict and corrupt transfer.
- [ ] M06.T02 Demonstrate recovery from a failed replacement and a verified restore preserving history.
- [ ] M06.T03 Exercise authorized real Steam, Decky, cloud, suspend and uninstall paths.
- [ ] M06.T04 Retest critical fixes and document measurements and unsupported cases.

## Acceptance criteria

Recovery demonstrated, no critical loss issues, technical review delivered. Supported workflows have actual target-device evidence. Every known critical loss issue in scope is resolved. Present the review to the maintainers as well as the repository.

## Decisions made

[ADR-001](../decisions/ADR-001.md) applies. The design above is proposed. No milestone-specific ADR has been accepted.

## Known issues

Hardware access, account authorization, packaging formats and performance thresholds remain open.

## Deferred work

M07 expands features and revises the review. M08 handles public readiness.

## Verification evidence

No implementation checks run for M06. Record commands, environment, results and pending hardware in the [test matrix](../TEST_MATRIX.md) as work lands.

## Implementation progress

Planning notes only. No M06 implementation or validation yet.

## Next action

M06.01 — Define a consent-aware validation table with disposable inputs, known-good backups and explicit stop conditions.

## Required technical review

At M06 create `docs/TECHNICAL_DEEP_DIVE.md` based only on implemented behavior and measured evidence. Present major findings directly to the maintainers. Refresh after M07 and M08. Include these sections.

- A–C. Users, problem, use cases, original work and third-party responsibilities. Diagram architecture, boundaries, communications and dependencies. Annotate the repository tree down to significant modules and configuration.
- D–E. Trace startup, daemon, discovery, Steam launch, save writes, exit, sync success/failure, offline, suspend/resume, conflicts, restore, plugin opening, manual transfers and shutdown. Explain actual Rust functions and excerpts, ownership, borrowing, traits, errors, concurrency, async, strengths and difficulties.
- F–G. Work through identity, scanning, hashing, metadata, ancestry, decisions, concurrency, retries, corruption, recovery, guarantees, remaining risks and algorithmic complexity. Explain schemas, keys, relationships, indexes, migrations, transactions, journals and configuration.
- H–K. Explain each used dependency, process/API control and failure. Compare platform paths, permissions, links, case, removable media, sandboxes, services, Steam, installs and packaging. Trace desktop rendering, state and communication. Cover Decky lifecycle, controller focus, game context, IPC, independent failure and distribution limits.
- L–O. Review validation, privacy, locking, credentials, atomicity, backups, diagnostics and unresolved risks. Tie unit, integration, regression, fault, hardware and CI checks to guarantees and gaps. Report measured resource usage and bottlenecks only. Explain decisions, alternatives, costs and future improvements.
- P–Q. Show build, run, debugging a failed sync, adding profiles/providers/tests, modifying the engine and clients, and packaging. Give a truthful professional summary and examples of verified accomplishments. Distinguish owner decisions, AI-assisted code and third-party work. No invented metrics or adoption.
- R. Trace Silent Hill through Steam and DuckStation from Deck save to Windows resume, then divergent offline edits preserving both versions. Trace a Quick Access sync request and reply. Once implemented, trace one-game PC-to-Deck setup including dependencies, capacity, compatibility and validation. Cite actual paths, functions, types, database operations, processes, I/O and communication. Explicitly mark unimplemented paths.
