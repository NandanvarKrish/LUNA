# Feature: Package Management

## 1. Overview
**Package Management** allows LUNA to discover installed desktop software and CLI packages, search platform package repositories, preview install/update/uninstall commands and dependencies, and execute user-confirmed software management across macOS, Windows, and Linux.

## 2. Purpose
To make finding, inspecting, updating, and safely removing software effortless through natural language—while preventing blind terminal commands or surprise system modifications.

## 3. Problem Statement
Users frequently forget whether an app was installed via Homebrew, `pip`, `npm`, `winget`, `apt`, or manual `.dmg` drag-and-drop, and deciphering package conflicts or outdated software manually requires juggling multiple CLI tools.

## 4. Goals
- Discover installed applications and managed packages cleanly offline.
- Integrate with native platform package managers (`brew` on macOS; `winget`/`chocolatey` on Windows; `apt`/`dnf`/`flatpak` on Linux).
- Always generate **exact command previews**, dependency summaries, and **mandatory confirmation** before any install, upgrade, or removal.

## 5. Detailed Functionality
- **Installed Software Discovery:** List native apps (`/Applications` on macOS, registry/Start Menu on Windows, `.desktop`/packages on Linux) and CLI packages (`brew list`, `pip list`, etc.).
- **Package Discovery:** Search available packages/casks via platform package managers (online/cached index).
- **Installation, Updates & Uninstallation:** Check outdated packages, stage updates, install requested tools, or cleanly uninstall packages.
- **Dependency Handling & Conflict Preview:** Surface dependencies to be added or orphaned packages before running changes.
- **Platform-Specific Package Management:** Clean adapter per OS/ecosystem (Homebrew formulae + casks on macOS, `winget` on Windows, `apt`/`flatpak` on Linux).
- **Command Previews & Confirmation:** Display exact command (`brew upgrade ffmpeg`), version delta, and require explicit user approval.
- **Failure Recovery:** Parse exit logs, suggest documented fixes (e.g., locked brew lockfile or missing Xcode CLT), and report partial upgrades honestly.

## 6. User Experience
- **Software Inventory View:** Searchable list of installed apps/packages grouped by manager (`macOS Apps`, `Homebrew`, `Python`, etc.).
- **Change Preview Card:** Before any mutation, shows `Action`, `Package`, `Current → Target Version`, `Dependencies`, and exact shell command.

## 7. Voice Interaction
- *"Check if ffmpeg is installed and what version it is"*
- *"List my outdated Homebrew packages"*
- *"Install ripgrep"* (triggers visual/explicit confirmation preview before running).

## 8. Text and Visual Interaction
- Structured diff table of outdated packages with checkboxes for selective approval and streaming terminal output drawer during execution.

## 9. Internal Working Mechanism
1. Detect available package managers on host PATH via read-only probes (`which brew`, `which winget`, `which apt`).
2. Read-only queries (`list`, `info`, `outdated`) run structured JSON/text parsers where supported (`brew info --json=v2`).
3. Mutating operations build an immutable **Command Plan** (`argv` array, never raw shell string).
4. Pass to **Security & Permission Engine** (`T2/T3 System-Changing` tier) → await explicit user confirmation → run subprocess with streamed stdout/stderr → verify post-condition (`brew list --versions <pkg>`).

## 10. Architecture
Operates as a specialized adapter within **Computer Control / Tool Engine**, gated by **Security and Permission Engine** and optionally assisted by **Browser/Internet Engine** (for online repo lookups). See [PACKAGE_GAMING_MEDIA_AND_PRODUCTIVITY_INTEGRATIONS.md](../14_Integrations_and_Plugins/PACKAGE_GAMING_MEDIA_AND_PRODUCTIVITY_INTEGRATIONS.md).

## 11. Required Components
- Platform Package Manager Detector
- Per-Manager Adapters (`brew`, `winget`, `apt`, `pip`/`uv`, etc.)
- Command Preview & Dependency Formatter
- Subprocess Runner & Output Parser
- Post-Install/Uninstall Verifier

## 12. AI Models and Runtime
- Deterministic subprocess & JSON parsing handles discovery and execution.
- `qwen2.5-coder:7b` (4.7 GB) or `qwen3:8b` (5.2 GB) assists with explaining package descriptions, diagnosing build/dependency errors, or mapping user intent ("PDF merger CLI") to candidate queries (`PROPOSED`).

## 13. Technologies and Libraries
- Subprocess execution in Python/Rust using explicit `argv` lists (`subprocess.run` / `tokio::process::Command`).
- Native manager JSON APIs where available (`brew info --json=v2`).

## 14. Data Flow
`User Query` → `Manager Detection` → `Read-Only Discovery / Search` → `Command & Dependency Preview` → `User Confirmation` → `Subprocess Execution` → `Post-Action Version Verification`.

## 15. Permissions
- **Mandatory Confirmation:** Every install, upgrade, uninstall, or repository add requires explicit user approval.
- **Privilege Elevation:** LUNA should not cache `sudo` passwords; if a Linux `apt` install requires elevation, prompt via native OS auth dialog (`pkexec`/GUI) or instruct the user to run the previewed command.

## 16. Security and Privacy
- Strict `argv` execution (zero shell injection via package names).
- Warn users when installing unverified third-party taps/casks or packages with low trust signals.
- Respect Offline Lock (block remote `search`/`install` while offline; still allow local `list`).

## 17. Dependencies
- Depends on: [Security and Privacy](./FEATURE_SECURITY_AND_PRIVACY.md), [AI Assistant and Intelligence](./FEATURE_AI_ASSISTANT_AND_INTELLIGENCE.md), optional [Internet Tools](./FEATURE_INTERNET_TOOLS.md) (for remote repo metadata).

## 18. Error Handling
- Package manager not installed → report absence cleanly and offer manual install instructions.
- Network timeout or hash mismatch → abort install, keep existing version intact, display raw stderr log.
- Partial upgrade failure → list succeeded vs failed packages explicitly.

## 19. Performance Requirements
- Local installed software scan: < 2 seconds.
- Streaming output displayed in real time during downloads/compiles.

## 20. Testing and Acceptance Criteria
- Unit tests for `argv` sanitization and JSON output parsing across `brew`/`winget`/`apt` fixtures.
- Integration tests verifying confirmation gate blocks unapproved installs and post-install verifier confirms binary presence.

## 21. Limitations
- Manually installed `.dmg` / zip apps outside Homebrew Casks cannot be automatically upgraded through a package manager.
- Enterprise-managed devices may restrict software installation policies.

## 22. Future Scope
- Snapshot/export of system package manifests (`Brewfile` / `winget` export) for machine backup (`FUTURE`).

## 23. Related Documentation
- [PACKAGE_GAMING_MEDIA_AND_PRODUCTIVITY_INTEGRATIONS.md](../14_Integrations_and_Plugins/PACKAGE_GAMING_MEDIA_AND_PRODUCTIVITY_INTEGRATIONS.md)
- [FEATURE_SECURITY_AND_PRIVACY.md](./FEATURE_SECURITY_AND_PRIVACY.md)
- [FEATURE_SYSTEM_MONITORING.md](./FEATURE_SYSTEM_MONITORING.md)
- [FEATURE_PRIORITIZATION.md](./FEATURE_PRIORITIZATION.md)

## 24. Decision Status
- Safe preview + confirmation-gated package management: `PROPOSED` (Tier 3 priority)
- Supported package managers per OS phase: `UNDECIDED`
