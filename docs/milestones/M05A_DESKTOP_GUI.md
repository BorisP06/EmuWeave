# M05A — Desktop application

## Status

Not Started

## Objective

Control real operations with Tauri.

## Product requirements

[Product plan](../../PROJECT_PLAN.md) — Make core operations accessible and understandable from desktop, including a 1280×800 handheld display.

## Dependencies

M04.

## Scope

Tauri 2, React, TypeScript and Vite, connected to the existing Rust backend. Include additional verified emulator profiles as practical.

## Out of scope

Frontend sync algorithms, credential storage, full library transfer and Decky controls.

## Proposed implementation

Bind typed request and event contracts to accessible views. Keep blocking I/O out of rendering. Use a dark theme, readable hierarchy, subtle accents, clear focus and responsive navigation.

## Engineering tasks

- [ ] M05A.01 Define backend capability and error mappings for the desktop client.
- [ ] M05A.02 Initialize Tauri and a typed React shell with responsive navigation.
- [ ] M05A.03 Build status, last success, active emulator, games, devices and pending work views.
- [ ] M05A.04 Connect discovery, custom paths, policy controls and additional profile evidence.
- [ ] M05A.05 Add cloud setup, settings, startup preferences and optional notifications.
- [ ] M05A.06 Connect save inspection, manual sync, history, diagnostics and progress.
- [ ] M05A.07 Implement backup browsing, verified restore and conflict review with previews.
- [ ] M05A.08 Validate focus, keyboard, scaling, controller feasibility and reconnect behavior.

## Relevant files and components

Proposed `apps/desktop/`, typed IPC client and [profile matrix](../EMULATOR_SUPPORT.md).

## Data model

Capability snapshot, view state, operation IDs, progress events, conflict branches, restore preview and sanitized errors.

## Safety considerations

Require confirmation for risky actions. Revalidate in Rust. Avoid exposing secrets or reporting a stale success as a live connection.

## Testing requirements

- [ ] M05A.T01 Test state rendering, navigation and accessibility at 1280×800 and larger sizes.
- [ ] M05A.T02 Drive real synthetic sync, backup, conflict and restore through the GUI.
- [ ] M05A.T03 Disconnect the daemon during a long operation and verify responsive recovery.

## Acceptance criteria

Responsive, accessible dashboard and recovery actions. All offered controls invoke real capabilities. Users can inspect progress and recover a synthetic conflict without the CLI.

## Decisions made

[ADR-001](../decisions/ADR-001.md) applies. The design above is proposed. No milestone-specific ADR has been accepted.

## Known issues

State refresh strategy, frontend tooling versions and platform webview requirements need verification.

## Deferred work

M05B covers Gaming Mode. M07 adds expanded library and installation workflows.

## Verification evidence

No implementation checks run for M05A. Record commands, environment, results and pending hardware in the [test matrix](../TEST_MATRIX.md) as work lands.

## Implementation progress

Planning notes only. No M05A implementation or validation yet.

## Next action

M05A.01 — Map available daemon operations and events to dashboard states, including offline, stale and unavailable.
