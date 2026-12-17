# PACKAGING, DISTRIBUTION, AND UPDATES

> **Decision Status:** `CONFIRMED` / `ACCEPTED DIRECTION` (macOS-First Distribution, `DEC-021`) | `PROPOSED` (Packaging & Onboarding Strategy) | `UNDECIDED` (Stack Packaging Details, `OQ-05`, `OQ-06`)

---

## 1. Platform Packaging Strategy (`PROPOSED`)

| Platform | Target Format | Signing & OS Trust Requirements | Sidecar / Runtime Notes |
|---|---|---|---|
| **macOS (Primary Dev)** | Signed & Notarized `.app` inside `.dmg` | **Apple Developer ID + Notarization + Hardened Runtime** (`Info.plist` usage strings for Mic, Screen Recording, Accessibility, Automation) | Critical so macOS TCC permissions stay stable across app restarts and updates |
| **Windows (`PROPOSED`)** | MSI / NSIS installer (`.exe`) | Authenticode signing (reduces SmartScreen warnings) | Bundled Python/runtime or sidecar isolation |
| **Linux (`PROPOSED`)** | AppImage / `.deb` / Flatpak | Desktop portal compatibility (PipeWire/Wayland) | Handle system Python vs bundled venv cleanly |

---

## 2. Zero-Duplicate Model Onboarding (`CONFIRMED` Principle)

During first-run setup, LUNA's onboarding wizard must:
1. **Scan Existing Local Assets First:** Detect installed Ollama daemon & local models (`qwen3.5:9b`, `qwen3:8b`, `qwen2.5-coder:7b`, `qwen3-vl:4b`, `glm-ocr:latest`) and local Hugging Face caches (`~/.cache/huggingface/hub/`).
2. **Validate Integrity Before Use:** Verify snapshot completeness (flagging any incomplete blobs) before registering models.
3. **Never Re-Download Existing Weights:** Point LUNA's runtime directly to discovered local caches when compatible.
4. **Opt-In Downloads Only:** If a user lacks models on a fresh machine, show exact disk size + RAM requirement (informed by [HARDWARE_CONSTRAINTS_AND_SCALING.md](../12_Local_Infrastructure/HARDWARE_CONSTRAINTS_AND_SCALING.md)) and require explicit click before downloading—keeping core app usable offline once models are present.

---

## 3. Update Mechanism

- **App Updates:** Signed delta/installer updates (e.g., Tauri updater) that preserve user SQLite databases, settings, and model caches untouched.
- **Model Updates:** Manual or user-confirmed only—never silently pulling multi-GB model updates in the background and overwriting a benchmarked local model version.

---

## 4. Related Documentation

- [OPERATIONS_MAINTENANCE_AND_MIGRATIONS.md](./OPERATIONS_MAINTENANCE_AND_MIGRATIONS.md) — Upgrades, backups, and uninstall cleanup.
- [OS_INTEGRATION_MACOS_WINDOWS_LINUX.md](../06_Computer_Control/OS_INTEGRATION_MACOS_WINDOWS_LINUX.md) — macOS TCC signing dependencies.
- [LOCAL_AI_MODELS.md](../12_Local_Infrastructure/LOCAL_AI_MODELS.md) — Model cache reuse rules.
- [FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md](../11_Technology_Stack/FRONTEND_AND_DESKTOP_SHELL_CANDIDATES.md) — Tauri 2 packaging advantages.
