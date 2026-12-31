# M04 — Background automation

## Status

Not Started

## Objective

Coordinate lifecycle and clients in Rust.

## Product requirements

[Product plan](../../PROJECT_PLAN.md) — Coordinate safe background sync independently of open clients. Preserve users' normal Steam and offline workflows.

## Dependencies

M01–M03.

## Scope

User-level daemon, launch integration, lifecycle observation, suspend recovery, operation queue, local IPC and Decky feasibility.

## Out of scope

Mandatory wrappers, silent shortcut changes, system-wide installation and graphical controls.

## Proposed implementation

Prototype explicit state transitions with a fake emulator. Compare process observation with a reversible wrapper that gates launch. Treat filesystem events as rescan hints. Evaluate systemd user services and Windows user startup behind consent.

## Engineering tasks

- [ ] M04.01 Define lifecycle transitions and exclusive operation ownership.
- [ ] M04.02 Implement user-level daemon shutdown, restart and pending work recovery.
- [ ] M04.03 Protect local IPC, validate client requests and coordinate competing operations.
- [ ] M04.04 Monitor file and process activity with bounded settling and rescan logic.
- [ ] M04.05 Implement reversible pre-launch checks preserving arguments, environment and working directory.
- [ ] M04.06 Handle offline choice, exit, crash, suspend and resume safely.
- [ ] M04.07 Validate Steam ROM Manager and non-Steam launch paths and investigate ES-DE.
- [ ] M04.08 Evaluate Decky bridge feasibility and document opt-in service installation and removal.

## Relevant files and components

Proposed daemon, IPC and platform modules, CLI launch and service commands, synthetic process harness.

## Data model

Lifecycle state, active session, queued operation, lock owner, client request ID, capabilities and event sequence.

## Safety considerations

Detection can be late. Never replace during play. Offer retry, offline continuation, verified local play, conflict review or cancel. Avoid unnecessary wakeups. No unauthenticated network API.

## Testing requirements

- [ ] M04.T01 Race two clients with one active writer and confirm exclusive execution.
- [ ] M04.T02 Exercise missed events, delayed writes, crashes, disconnects and restart.
- [ ] M04.T03 Verify wrapper preserves quoted arguments and offline launch behavior.
- [ ] M04.T04 Simulate sleep and storage loss, then test supported launch paths with consent.

## Acceptance criteria

Independent backend and documented safe launches. Automatic work runs with no GUI. Supported pre-launch guarantees, fallback behavior and safe post-exit timing are documented and tested.

## Decisions made

[ADR-001](../decisions/ADR-001.md) applies. The design above is proposed. No milestone-specific ADR has been accepted.

## Known issues

IPC mechanism, per-user access rules, suspend signals and installation ownership are unresolved.

## Deferred work

M05A and M05B build clients. M06 measures idle cost on hardware.

## Verification evidence

No implementation checks run for M04. Record commands, environment, results and pending hardware in the [test matrix](../TEST_MATRIX.md) as work lands.

## Implementation progress

Planning notes only. No M04 implementation or validation yet.

## Next action

M04.01 — Specify transitions for launch during download, active play, late writes and resume using a fake emulator.
