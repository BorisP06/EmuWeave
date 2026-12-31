# Emulator support matrix

No emulator is implemented or verified. This is a research queue inherited from the product plan. It makes no claim about current EmuDeck availability, supported platforms, licensing or maintained builds. Some candidates may be discontinued. Never fetch untrusted binaries. Prioritize legitimate existing installations.

Each row names questions for research. OS and installation columns describe checks to perform. W = Windows 11, S = SteamOS, L = desktop Linux. A dash means no verified support.

| Priority / candidate | OS to investigate | Installation to investigate | Save category to validate | Main limitation to check | Verified OS / method | Status |
| --- | --- | --- | --- | --- | --- | --- |
| 1 DuckStation | W/S/L | Native, portable, EmuDeck | PS memory cards | Shared vs per-game cards | — | Planned |
| 2 PCSX2 | W/S/L | Native, portable, EmuDeck | PS2 cards | Folder vs file and shared slots | — | Planned |
| 3 RetroArch | W/S/L | Native, sandbox, EmuDeck | Battery saves and core data | Per-core path overrides and collisions | — | Planned |
| 4 Dolphin | W/S/L | Native, sandbox, EmuDeck | GameCube cards, per-title data | Shared storage boundaries | — | Planned |
| 5 RPCS3 | W/S/L | Native, EmuDeck | Internal title saves | Profile isolation | — | Planned |
| PPSSPP | W/S/L | Existing install | Per-game directories | Game identifiers | — | Planned |
| Cemu | W/S/L | Existing install | Title data | Account boundaries | — | Planned |
| Azahar | W/S/L | Existing install | Internal storage | Storage layout | — | Planned |
| melonDS | W/S/L | Existing install | Cartridge saves | Naming overrides | — | Planned |
| mGBA | W/S/L | Existing install | Battery saves | Save type | — | Planned |
| Flycast | W/S/L | Existing install | Virtual cards | Shared card scope | — | Planned |
| Xemu | W/S/L | Existing install | Internal storage | Disk image boundaries | — | Planned |
| Xenia | W/S/L | Existing install | Profile saves | Identity separation | — | Planned |
| PrimeHack | W/S/L | Existing install | Game-specific data | Fork compatibility | — | Planned |
| ScummVM | W/S/L | Existing install | Engine-specific saves | Engine versions | — | Planned |
| DOSBox | W/S/L | Existing install | Game-specific files | Per-game mappings | — | Planned |
| MAME | W/S/L | Existing install | NVRAM | Machine revisions | — | Planned |
| Supermodel | W/S/L | Existing install | NVRAM | Version changes | — | Planned |
| Model 2 Emulator | W/S/L | Existing install | Game-specific files | Platform availability | — | Planned |
| Vita3K | W/S/L | Existing install | Per-title storage | Profile boundaries | — | Planned |
| shadPS4 | W/S/L | Existing install | Per-title storage | Format maturity | — | Planned |
| Ryujinx | W/S/L | Existing install | Profile saves | Availability and profile isolation | — | Planned |
| Yuzu | W/S/L | Existing install | Profile saves | Availability and profile isolation | — | Planned |
| Other EmuDeck emulators and cores | W/S/L | Existing install | To classify | Verify upstream first | — | Planned |

## Evidence rules

Record upstream and EmuDeck source URLs, dates, emulator versions, executable/process identity, installation owner, OS, roots and overrides, file patterns, save/card/state locations, grouping, formats, compatibility, portable content and known limitations before promoting a row. Split by platform and install type when evidence differs. Keep private paths and files out of evidence.

Progress from Planned to Researched, Experimental, Fixture-tested, Hardware-tested and Supported only with linked evidence. Mark Unsupported or Deprecated where appropriate. A passing synthetic mapping test cannot establish hardware compatibility. Validate native saves before optional states. Reject unsafe cross-version, region, core, settings or serialization combinations. See [M03](milestones/M03_EMULATOR_PROFILES.md).
