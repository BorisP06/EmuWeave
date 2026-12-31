# M05B — Decky Loader plugin

## Status

Not Started

## Objective

Manage saves in Gaming Mode.

## Product requirements

[Product plan](../../PROJECT_PLAN.md) — Use Quick Access for common save actions while the daemon remains independent of Decky.

## Dependencies

M04, after M05A in roadmap.

## Scope

Optional TypeScript/React client, supported bridge, game context, controller-friendly operation and safe disconnects.

## Out of scope

Replicating engine logic, direct file changes, storing credentials and advanced BIOS or ROM transfers.

## Proposed implementation

Check official Decky templates. Use a minimal bridge to protected local IPC, with Python only if justified. Render compact dark views, clear focus, touch support and lightweight notifications.

## Engineering tasks

- [ ] M05B.01 Validate the supported plugin template, backend lifecycle and privilege boundary.
- [ ] M05B.02 Scaffold the optional plugin and implement capability negotiation and reconnect.
- [ ] M05B.03 Display current and last-known status, provider, devices, automatic mode and pending transfers.
- [ ] M05B.04 Identify current or recent games and associated cards with explicit manual fallback.
- [ ] M05B.05 Connect sync scopes, remote checks and queued post-exit work.
- [ ] M05B.06 Provide backup visibility, supported restore actions, conflicts, history and diagnostics.
- [ ] M05B.07 Connect pause, resume, automatic controls and pending operation management.
- [ ] M05B.08 Validate Quick Access navigation and safe restart, removal and daemon disconnection.

## Relevant files and components

Proposed `apps/decky-plugin/`, supported bridge and shared daemon contract.

## Data model

Current game match with confidence, selected scope, availability timestamp, pending job and action result.

## Safety considerations

Never invent connectivity. Queue unsafe requests until exit. Client failure must leave locks and recovery with the daemon. Installation requires authorization.

## Testing requirements

- [ ] M05B.T01 Test D-pad, controller and touch without routine typing in supported Gaming Mode.
- [ ] M05B.T02 Exercise ambiguous Steam shortcuts, ES-DE fallback and active game queuing.
- [ ] M05B.T03 Disconnect and restart the plugin during transfers and verify continued daemon work.
- [ ] M05B.T04 Check invalid IPC, version mismatch, stale state, conflicts and backup visibility.

## Acceptance criteria

Controller workflows verified, disconnects safe. Users can manage supported save workflows from Quick Access. Plugin removal leaves automatic synchronization working.

## Decisions made

[ADR-001](../decisions/ADR-001.md) applies. The design above is proposed. No milestone-specific ADR has been accepted.

## Known issues

Current Decky compatibility, bridge privileges and reliable game identification are unverified.

## Deferred work

M06 confirms reliability on target hardware. M07 adds individual content and installation actions.

## Verification evidence

No implementation checks run for M05B. Record commands, environment, results and pending hardware in the [test matrix](../TEST_MATRIX.md) as work lands.

## Implementation progress

Planning notes only. No M05B implementation or validation yet.

## Next action

M05B.01 — Verify current Decky documentation, official template and backend privilege model against the daemon IPC contract.
