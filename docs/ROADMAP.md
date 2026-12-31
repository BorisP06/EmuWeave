# Roadmap

[Current handoff](STATUS.md) · [Product requirements](../PROJECT_PLAN.md) · [Session rules](../AGENTS.md)

M01 is complete for synthetic data. Stop at review. When requested, resume with M02.01 and contract research before any provider access.

| Milestone | Status | Dependencies | Objective | Completion evidence |
| --- | --- | --- | --- | --- |
| [M00 — Project foundation](milestones/M00_PROJECT_FOUNDATION.md) | Complete | Local development tools | Build a read-only CLI and reproducible test workspace | Local checks pass, isolated fixtures and handoff verified |
| [M01 — Local synchronization engine](milestones/M01_SYNC_ENGINE.md) | Complete | M00 | Exchange synthetic progress safely | Conflicts preserved, retries idempotent, recovery and restore demonstrated |
| [M02 — Real cloud transport](milestones/M02_CLOUD_TRANSPORT.md) | Not Started | M01 + provider consent | Move synthetic revisions via rclone and Google Drive | Authorized verified round trip survives provider failures |
| [M03 — Emulator discovery and profiles](milestones/M03_EMULATOR_PROFILES.md) | Not Started | M01, M02 in sequence | Map compatible native saves across installs | Read-only discovery and validated fixture mappings |
| [M04 — Background automation](milestones/M04_BACKGROUND_AUTOMATION.md) | Not Started | M01–M03 | Coordinate lifecycle and clients in Rust | Independent backend and documented safe launches |
| [M05A — Desktop application](milestones/M05A_DESKTOP_GUI.md) | Not Started | M04 | Control real operations with Tauri | Responsive, accessible dashboard and recovery actions |
| [M05B — Decky Loader plugin](milestones/M05B_DECKY_PLUGIN.md) | Not Started | M04, after M05A in roadmap | Manage saves in Gaming Mode | Controller workflows verified, disconnects safe |
| [M06 — Personal reliability release](milestones/M06_PERSONAL_RELIABILITY.md) | Not Started | M01–M05B + authorized hardware | Prove real two-device reliability | Recovery demonstrated, no critical loss issues, technical review delivered |
| [M07 — Expanded emulation management](milestones/M07_EXPANDED_MANAGEMENT.md) | Not Started | M06 | Prepare selected games and dependencies | Approved selective operations verified without disrupting saves |
| [M08 — Release preparation](milestones/M08_OPEN_SOURCE_RELEASE.md) | Not Started | M06 + selected M07 scope | Prepare a maintainable distribution | License and packages reviewed, public actions separately approved |

The order reflects implementation priorities. Desktop and Decky both depend on the daemon and can operate independently. For substantial M07 submilestones add dedicated checklists and link them here and from M07. Keep stable task IDs and record evidence in the [test matrix](TEST_MATRIX.md).
