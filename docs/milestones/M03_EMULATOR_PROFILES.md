# M03 — Emulator discovery and profiles

## Status

Not Started

## Objective

Map compatible native saves across installs.

## Product requirements

[Product plan](../../PROJECT_PLAN.md) — Map legitimate installations to native save groups without mutating files. Prioritize DuckStation, PCSX2 and RetroArch.

## Dependencies

M01, M02 in sequence.

## Scope

Windows, SteamOS, EmuDeck and custom layouts, version checks, portable classification and read-only discovery.

## Out of scope

Installing emulators, changing settings, binary card merging and universal save-state support.

## Proposed implementation

Research official sources first. Validate human-readable profiles against simulated platform roots. Add narrow Rust handlers only for layouts requiring more logic.

## Engineering tasks

- [ ] M03.01 Record current sources and layout evidence for DuckStation.
- [ ] M03.02 Define profile schema, validation and override precedence.
- [ ] M03.03 Detect native, portable, EmuDeck and sandbox installations in approved roots.
- [ ] M03.04 Map DuckStation card modes and shared-game impact.
- [ ] M03.05 Map PCSX2 memory card storage and version constraints.
- [ ] M03.06 Map RetroArch core-specific saves and overrides.
- [ ] M03.07 Classify portable content and reject incompatible states or machine-specific settings.
- [ ] M03.08 Update compatibility evidence and begin authorized installation checks where available.

## Relevant files and components

Proposed `profiles/` and resolver modules, [compatibility matrix](../EMULATOR_SUPPORT.md), synthetic installation fixtures.

## Data model

Profile ID, name, platform, method, version, executable and process matchers, roots, patterns, groups, optional states, constraints, content policies, sources and validation status.

## Safety considerations

Limit discovery to allowed roots. Detect symlinks, junctions, aliases, removable storage and ambiguous matches. Never test against personal files automatically.

## Testing requirements

- [ ] M03.T01 Simulate each initial emulator across relevant OS and installation layouts.
- [ ] M03.T02 Test malformed profiles, path overrides, missing SD, case differences and Unicode.
- [ ] M03.T03 Prove shared cards map once, incompatible combinations fail closed and fixtures remain unchanged.

## Acceptance criteria

Read-only discovery and validated fixture mappings. Document validated environments, unsupported cases and any remaining hardware checks per profile.

## Decisions made

[ADR-001](../decisions/ADR-001.md) applies. The design above is proposed. No milestone-specific ADR has been accepted.

## Known issues

Current upstream layouts, install methods and OS compatibility require research. A profile draft is insufficient evidence.

## Deferred work

M04 integrates process events. M05A and M07 expand coverage. M06 verifies supported hardware.

## Verification evidence

No implementation checks run for M03. Record commands, environment, results and pending hardware in the [test matrix](../TEST_MATRIX.md) as work lands.

## Implementation progress

Planning notes only. No M03 implementation or validation yet.

## Next action

M03.01 — Verify official DuckStation and EmuDeck sources and document card-mode layout hypotheses for synthetic fixtures.
