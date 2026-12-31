# M02 transport contract

Only synthetic data is in scope. No command searches the default rclone configuration. Never supply credentials in arguments, reports, issues or source control.

## M02.01 probes

Use the official [rclone downloads](https://rclone.org/downloads/) and verify the release checksum. The development baseline is rclone 1.76.1. Resolve an installed native binary from PATH and require a compatible version before contacting storage. Keep rclone optional for the ordinary CLI.

| Operation | Expected evidence | Failure policy |
| --- | --- | --- |
| [version](https://rclone.org/commands/rclone_version/) | First line with numeric rclone release | Missing executable or unsupported version blocks the run |
| [listremotes --json](https://rclone.org/commands/rclone_listremotes/) | A single file-sourced remote matching the requested name and backend | Reject ambiguity, indirect remotes and environment overrides. Never echo names or descriptions |
| [lsjson](https://rclone.org/commands/rclone_lsjson/) | A bounded listing of the new synthetic namespace | Verify names, sizes and uniqueness. Reject unreadable or ambiguous history |
| [copyto](https://rclone.org/commands/rclone_copyto/) | Stage locally, request immutable transfer with existing destinations skipped | Never overwrite or delete. Read back every dependency before publishing |
| [cat --count](https://rclone.org/commands/rclone_cat/) | Up to the limit plus one byte | Reject excess bytes and compare to trusted size and digest |

rclone controls authentication. Its [Drive documentation](https://rclone.org/drive/) describes the restricted drive.file scope, client ID visibility, duplicate names and shortcuts. Use an isolated test account with a consistent client ID and a separate private config. Disable shortcuts and native document export. No automatic repair or deduplication.

The [exit codes](https://rclone.org/docs/#list-of-exit-codes) alone cannot distinguish all [Google Drive errors](https://developers.google.com/workspace/drive/api/guides/handle-errors). Classify recognized auth, storage quota and throttling signals before generic codes. Suppress both raw streams on failure. Unknown failures require review.

## Run without an account

Install a trusted stable rclone 1.x release at least 1.76.1 on an absolute PATH entry. Run `cargo run -p emuweave-cli -- transport local`. This creates a disposable config with exactly one local backend. It runs the same two-device scenario as `demo`, including verified restore and independent edits. No default config or login is needed. Doctor, demo, dry run and standard tests do not require rclone.

## Dedicated Drive test only

**Do not use a personal account.** This is a verification procedure for an explicitly authorized, isolated test Drive. No live test has been run. The operator must verify the test identity. A backend name cannot prove who owns an account.

1. Use a separate test identity and a trusted private configuration file outside the checkout. With [rclone config](https://rclone.org/commands/rclone_config/), create one Google Drive remote in that file using `rclone --config <absolute-private-config> config`. Follow the supported browser authorization flow with the test identity, prefer the restricted `drive.file` scope and keep the same client ID. Leave unrelated integrations and external helpers disabled. Keep the file private and writable for token refresh. This adapter has no interactive password prompt.
2. The remote name must start with an ASCII letter and have 2–48 ASCII letters, digits, hyphens or underscores. Never paste credentials or config contents into the CLI, repository or issue tracker. Use only a trusted config. Its path and the remote alias can be visible to local process inspection.
3. After explicit upload approval, use `emuweave transport drive --config <absolute-private-config> --remote <test-alias> --confirm-synthetic-upload`. The flag is required before config access. The adapter checks the binary, remote count, type and source, creates a fresh random folder and requires a successful empty listing before any object uploads. rclone may refresh credentials. The command leaves synthetic history on Drive, including partial results after failure. No cleanup command is run.
4. Record version, platform, two-way byte equality, restore and branch counts. Check for an interrupted transfer and a safe retry under approved conditions. Redact paths, account information, IDs, logs and secrets. A local run alone cannot close M02.07.

## M02.03 namespace and validation

One flat folder per run avoids additional directory races. Drive uses `EmuWeave-M02-v1-<random digest>` and local uses the lab's empty remote directory. All digests are 64 lowercase hexadecimal BLAKE3 characters.

| Key | Meaning |
| --- | --- |
| `object-<digest>` | One synthetic record identified by its exact bytes |
| `revision-<id>.json` | Canonical compact JSON with version 1 and the revision. The ID hashes the core revision serialization |
| Embedded device and metadata | Synthetic author A, B or C, sorted parents, logical card, format and sorted member sizes and digests. No account or machine identifiers |

One listing may contain at most 256 keys and 256 KiB of JSON. Manifests are at most 4 KiB. Only the two fixed-width lab members can pass verification. Re-encoding must reproduce the exact manifest bytes. Unknown files, directories, duplicate names and missing dependencies block use. Orphan objects cannot become history. The store compares listings before and after reads and remembers observed revisions within the session. An unseen, consistently omitted branch remains possible. See [ADR-004](decisions/ADR-004.md).

## Failures and retries

The runner closes stdin, caps captured output, disables ambient configuration and uses a 45-second deadline per child. The core cancellation flag interrupts active children and backoff. Local sessions keep SQLite retry state in the temporary lab. Explicit Drive sessions use the EmuWeave local data directory under `synthetic-drive-v1` for the lock and retry database. The only retry row contains a singleton key, attempt count and deadline. No queued shell commands, save bytes or account data.

Offline, temporary and timeout errors get three retries after 1, 2 and 4 seconds. Throttling uses 5, 10 and 20 seconds. A cancelled wait retains its deadline. A fresh authorized invocation respects an interrupted cooldown and starts a fresh lab. No unattended work resumes. Authentication, configuration, quota and unknown failures require operator review. Integrity failures require inspection. Missing or ambiguous data can never authorize deletion.
