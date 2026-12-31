# M08 — Release preparation

## Status

Not Started

## Objective

Prepare a maintainable distribution.

## Product requirements

[Product plan](../../PROJECT_PLAN.md) — Prepare an independent project that users can install, understand and maintain.

## Dependencies

M06 + selected M07 scope.

## Scope

Licensing and dependency review, release automation, community documentation, platform packaging and optional Decky distribution preparation.

## Out of scope

Publishing, pushing, store submission or external announcements without specific authorization.

## Proposed implementation

Audit repository contents and rights. Rehearse packaging and installation privately using clean environments. Prepare release notes, verification instructions and maintenance procedures.

## Engineering tasks

- [ ] M08.01 Audit history, names, privacy, dependency licenses and redistribution terms.
- [ ] M08.02 Review source and distribution licenses for the release and record the approved terms.
- [ ] M08.03 Review the existing feedback forms and security reporting, then complete contribution and maintenance policies.
- [ ] M08.04 Prepare installation, recovery and troubleshooting guides, sanitized screenshots and architecture diagrams.
- [ ] M08.05 Evaluate native Windows installers, AppImage or Flatpak and other supported packages.
- [ ] M08.06 Rehearse release automation, artifact verification, upgrade and rollback privately.
- [ ] M08.07 Review Decky packaging and prepare optional store submission materials.
- [ ] M08.08 Refresh the technical review and record release readiness and authorization separately.

## Relevant files and components

Proposed license, contribution files, `.github/` templates, package definitions, release workflow, README and technical review.

## Data model

Release inventory with version, target, dependency notices, artifact checks, compatibility evidence, rollback path and approval status.

## Safety considerations

Prevent accidental upload of credentials, paths, real saves, copyrighted files or unlicensed binaries. Keep dry runs private. Separate release preparation from publication.

## Testing requirements

- [ ] M08.T01 Audit clean source and artifact inventories and dependency rights.
- [ ] M08.T02 Build from locked inputs and verify clean installs, upgrades, recovery and removal.
- [ ] M08.T03 Test documentation against fresh environments and verify release jobs cannot publish during rehearsal.

## Acceptance criteria

License and packages reviewed, public actions separately approved. Provide reviewed installation and community material, reproducible verification evidence and a recorded approval boundary. Report actual publication separately.

## Decisions made

[ADR-001](../decisions/ADR-001.md) applies. The design above is proposed. No milestone-specific ADR has been accepted.

## Known issues

Source is public with limited [personal use and fork permission](../../README.md#use-and-forks). Broad licensing, marks, distribution rights, supported packaging targets and packaged release permission are unresolved.

## Deferred work

Post-release maintenance and additional platforms require separately tracked follow-up work.

## Verification evidence

No implementation checks run for M08. Record commands, environment, results and pending hardware in the [test matrix](../TEST_MATRIX.md) as work lands.

## Implementation progress

Public source hosting, issue forms and private vulnerability reporting were requested independently during M01. Release preparation and its acceptance tests are still pending.

## Next action

M08.01 — Inventory tracked history and packaged components for privacy, naming and license review before distributing release artifacts.
