# M07 — Expanded emulation management

## Status

Not Started

## Objective

Prepare selected games and dependencies.

## Product requirements

[Product plan](../../PROJECT_PLAN.md) — Expand practical EmuDeck coverage and let users prepare one selected game on another device without unnecessary library transfers.

## Dependencies

M06.

## Scope

Prioritize personal usefulness. Choose a bounded set of submilestones for compatible user-provided content, installation management, providers and client actions.

## Out of scope

Downloading proprietary material, transferring keys or secrets, mirroring platform executables or bulk library uploads by default.

## Proposed implementation

Inventory selected roots and resolve multi-file dependency groups. Preview editable categories, capacity and conflicts. Use a streaming low-priority queue and verify each selected item. Rediscover native installations after authorized changes.

## Engineering tasks

- [ ] M07.01 Prioritize scope and link substantial submilestone files here and in ROADMAP.
- [ ] M07.02 Expand verified emulator profiles, device coverage and diagnostics.
- [ ] M07.03 Compare inventories for duplicate or missing ROMs, ISOs, BIN/CUE, M3U and multi-disc dependencies.
- [ ] M07.04 Plan selective personal BIOS, firmware, updates, DLC, mods, patches, cheats and texture packs.
- [ ] M07.05 Classify compatible states, portable settings, controller profiles, artwork and metadata.
- [ ] M07.06 Build streaming transfers with space checks, progress, cancellation, retry and integrity verification.
- [ ] M07.07 Evaluate LAN, staged Syncthing and additional provider support without competing writers.
- [ ] M07.08 Design verified retention and export policies for independent backups.
- [ ] M07.09 Detect installation ownership and offer authorized trusted native installation or update with rollback.
- [ ] M07.10 Connect editable one-game plans and individual actions to desktop and Decky.
- [ ] M07.11 Validate resulting setup, document gaps and refresh the technical review.

## Relevant files and components

Proposed inventory, dependency planner, transfer queue, installer adapters and both clients. [Category policies](../../PROJECT_PLAN.md#expanded-management-and-default-policies).

## Data model

Game dependency graph, category policy, selected endpoints, bytes, available space, additions, replacements, warnings, approvals and distinct verification outcomes.

## Safety considerations

Keep manual transfers explicit. Respect EmuDeck ownership. Never silently downgrade or risk state compatibility through automatic updates. No hardware settings, machine paths or protected content. Avoid starving save work.

## Testing requirements

- [ ] M07.T01 Exercise missing discs, broken playlists, path escapes, storage loss, low space and interrupted large files.
- [ ] M07.T02 Verify cancellation, retries, integrity and concurrent save priority.
- [ ] M07.T03 Test missing PCSX2, incompatible versions and declined installation without side effects.
- [ ] M07.T04 Check category selection and distinguish verified files, installation, compatibility and launch.

## Acceptance criteria

Approved selective operations verified without disrupting saves. Record selected deliverables and separate deferred ones before closing. Show an approved one-game workflow with accurate missing requirements and independent verification.

## Decisions made

[ADR-001](../decisions/ADR-001.md) applies. The design above is proposed. No milestone-specific ADR has been accepted.

## Known issues

Scope, provider guarantees, supported native package channels and rollback feasibility remain open.

## Deferred work

M08 owns distribution. Track unselected expansions in linked follow-up milestones.

## Verification evidence

No implementation checks run for M07. Record commands, environment, results and pending hardware in the [test matrix](../TEST_MATRIX.md) as work lands.

## Implementation progress

Planning notes only. No M07 implementation or validation yet.

## Next action

M07.01 — Rank use cases by personal value and data risk, then define the first bounded submilestone and its verification gates.
