# M02 — Real cloud transport

## Status

Not Started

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

- [ ] M02.01 Document rclone version, supported remotes, configuration and connectivity probes.
- [ ] M02.02 Define provider outcomes and map exit codes to redacted errors.
- [ ] M02.03 Specify immutable namespaces for devices, objects, revisions and metadata.
- [ ] M02.04 Implement staged uploads, readback, manifest enumeration and verified downloads.
- [ ] M02.05 Persist safe retries with backoff and cancellation for offline and throttled sessions.
- [ ] M02.06 Handle concurrent publication without a single overwritable head.
- [ ] M02.07 Run an authorized synthetic Google Drive round trip in a dedicated namespace.

## Relevant files and components

Proposed provider adapter, process runner, mock contract tests and provider-specific ADR. See [architecture](../ARCHITECTURE.md).

## Data model

Remote object reference, manifest, transfer attempt, retry deadline, verification evidence and typed provider failure.

## Safety considerations

No live sync or bisync. Keep auth with rclone. Validate all names and manifests. Do not depend on remote rename, exclusive creation, clocks or a successful exit alone.

## Testing requirements

- [ ] M02.T01 Simulate missing binary, invalid remote, expired auth, quota, disconnection and throttling.
- [ ] M02.T02 Inject partial bytes, missing objects, stale listings and concurrent uploads.
- [ ] M02.T03 Verify both directions against an explicitly authorized provider with synthetic files.

## Acceptance criteria

Authorized verified round trip survives provider failures. Offline retries are safe, errors are actionable and separate histories survive simultaneous uploads. Real integration evidence is required.

## Decisions made

[ADR-001](../decisions/ADR-001.md) applies. The design above is proposed. No milestone-specific ADR has been accepted.

## Known issues

Provider consistency guarantees, readback cost and a permitted test remote remain open.

## Deferred work

M03 introduces profiles. M07 evaluates other providers and direct transport.

## Verification evidence

No implementation checks run for M02. Record commands, environment, results and pending hardware in the [test matrix](../TEST_MATRIX.md) as work lands.

## Implementation progress

Planning notes only. No M02 implementation or validation yet.

## Next action

M02.01 — Check official rclone and Drive docs and capture a sanitized discovery and connectivity contract for fake process tests.
