# M02 — Real cloud transport

## Status

Awaiting Verification

## Objective

Move synthetic revisions via rclone and Google Drive.

## Product requirements

[Product plan](../../PROJECT_PLAN.md) — Transport immutable progress via rclone while EmuWeave retains conflict and integrity decisions.

## Dependencies

M01 + provider consent.

## Scope

Google Drive, remote discovery and setup guidance, verified transfers, retry scheduling and offline behavior.

## Out of scope

Live emulator roots, personal account use without permission, arbitrary shell commands and secondary providers.

## Proposed implementation

Adapt the mock provider contract to a controlled rclone process. Upload verified objects before immutable manifests. Reconcile concurrent listings and verify downloaded bytes before promotion.

## Engineering tasks

- [x] M02.01 Document rclone version, supported remotes, configuration and connectivity probes.
- [x] M02.02 Define provider outcomes and map exit codes to redacted errors.
- [x] M02.03 Specify immutable namespaces for devices, objects, revisions and metadata.
- [x] M02.04 Implement staged uploads, readback, manifest enumeration and verified downloads.
- [x] M02.05 Persist safe retries with backoff and cancellation for offline and throttled sessions.
- [x] M02.06 Handle concurrent publication without a single overwritable head.
- [ ] M02.07 Run an authorized synthetic Google Drive round trip in a dedicated namespace.

## Relevant files and components

[Provider contract](../../crates/emuweave-core/src/sync/provider.rs), [rclone adapter](../../crates/emuweave-core/src/sync/cloud/mod.rs), [store](../../crates/emuweave-core/src/sync/cloud/store.rs), [failure tests](../../crates/emuweave-core/src/sync/cloud/tests.rs) and [transport contract](../TRANSPORT.md). See [architecture](../ARCHITECTURE.md).

## Data model

Remote object reference, manifest, transfer attempt, retry deadline, verification evidence and typed provider failure.

## Safety considerations

No live sync or bisync. Keep auth with rclone. Validate all names and manifests. Do not depend on remote rename, exclusive creation, clocks or a successful exit alone.

## Testing requirements

- [x] M02.T01 Simulate missing binary, invalid remote, expired auth, quota, disconnection and throttling.
- [x] M02.T02 Inject partial bytes, missing objects, stale listings and concurrent uploads.
- [ ] M02.T03 Verify both directions against an explicitly authorized provider with synthetic files.

## Acceptance criteria

Authorized verified round trip survives provider failures. Offline retries are safe, errors are actionable and separate histories survive simultaneous uploads. Real integration evidence is required.

## Decisions made

[ADR-004](../decisions/ADR-004.md) keeps planning and recovery in core, publishes a verified manifest last and derives heads from checked history.

## Known issues

No dedicated test account or config is available. Duplicate names and consistently hidden branches remain provider risks. The lab re-reads bounded history. A fresh invocation respects a pending Drive cooldown but starts a new namespace.

## Deferred work

M03 introduces profiles. M07 evaluates other providers and direct transport.

## Verification evidence

Local rclone v1.76.1 completed both directions, restore and independent edits. Two clients reconciled independent children. See [test evidence](../TEST_MATRIX.md) for local and simulated checks. No Drive connection.

## Implementation progress

M02.01–06 and M02.T01–02 verified in the synthetic lab. M02.07 and M02.T03 remain open. Acceptance requires live evidence.

## Next action

M02.07 — Only after explicit authorization and an isolated test account are available, follow the [Drive procedure](../TRANSPORT.md#dedicated-drive-test-only). Verify M02.T03, update evidence and reassess acceptance before M03.
