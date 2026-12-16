# FRONTEND AND DESKTOP SHELL CANDIDATES

> **Decision Status:** `UNDECIDED` (`OQ-05` — Requires Project Owner Approval)  
> **Supports Subsystem:** `1. Desktop Interface` ([SYSTEM_ARCHITECTURE.md](../10_System_Architecture/SYSTEM_ARCHITECTURE.md))

---

## 1. Desktop Shell: Tauri 2 vs Alternatives

### Tauri 2 (`PROPOSED` Candidate — `UNDECIDED`)
- **What It Does:** Rust-based desktop application host using the OS's native webview (WKWebView on macOS, WebView2 on Windows, WebKitGTK on Linux) instead of bundling Chromium.
- **Why Useful for LUNA:** Very small installer (~10–20 MB vs 100+ MB Electron) and significantly lower idle RAM (~50–150 MB vs 300–600+ MB Electron)—crucial on a **16 GB unified memory** machine running local 4B–9B models. Provides native Rust IPC, tray/menu-bar APIs, global shortcuts, and sidecar management.
- **Advantages:** Low RAM, native Rust security/OS bridge, cross-platform UI reuse, strong v2 plugin ecosystem.
- **Disadvantages:** WebView rendering differences between macOS Safari/WKWebView and Linux WebKitGTK; Rust compile times; requires macOS code-signing/notarization care for TCC permissions.
- **Alternatives:**
  - **Electron:** Identical Chromium rendering everywhere, mature ecosystem, **but** wastes ~300–600 MB RAM + bundles a second browser when Playwright may already run one.
  - **Native SwiftUI / AppKit:** Lowest RAM and cleanest macOS TCC/Accessibility/ScreenCaptureKit integration, **but** zero code reuse for Windows or Linux.
- **Hardware / Security Implications:** Strongest RAM preservation among cross-platform shells; strict CSP and typed Tauri commands prevent renderer access to raw OS APIs.
- **Recommendation:** `PROPOSED` **Tauri 2** if cross-platform desktop support is desired; **SwiftUI** only if owner commits to macOS-exclusive. **Decision Status: `UNDECIDED`.**

---

## 2. Frontend UI Stack (`PROPOSED` Candidates — `UNDECIDED`)

| Candidate | Purpose | Advantages | Disadvantages | Alternatives | Recommendation & Status |
|---|---|---|---|---|---|
| **React + TypeScript** | Component UI & type-safe state/IPC | Huge ecosystem, familiar from LUNA v1, strong TypeScript contracts with backend schemas | Re-render discipline needed for streaming LLM tokens | Svelte 5, SolidJS, Vue 3 | `PROPOSED` candidate / `UNDECIDED` |
| **Vite** | Frontend bundler & dev server | Instant HMR, fast builds, standard Tauri 2 template | None significant for webview UI | Rspack, esbuild | `PROPOSED` candidate / `UNDECIDED` |
| **Tailwind CSS** | Utility-first styling & design tokens | Rapid consistent dark/light theming, compact CSS bundle | Verbose JSX class lists without component primitives | CSS Modules, Panda CSS | `PROPOSED` candidate / `UNDECIDED` |
| **Zustand** | Lightweight client state store | Minimal boilerplate, fast subscriptions for streaming tokens/audio meters | Less opinionated structure for huge graphs | Redux Toolkit, Jotai | `PROPOSED` candidate / `UNDECIDED` |
| **Framer Motion** | UI & voice-orb animations | Smooth transitions for floating voice pill & drawer | Adds bundle weight; must respect `prefers-reduced-motion` | CSS animations, Motion One | `PROPOSED` (use selectively) / `UNDECIDED` |
| **Lucide** | Clean vector icon set | Consistent, lightweight tree-shakeable SVGs | Generic unless paired with custom LUNA voice/brand glyphs | Phosphor Icons, Heroicons | `PROPOSED` candidate / `UNDECIDED` |

---

## 3. Related Documentation

- [TECHNOLOGY_STACK_EVALUATION.md](./TECHNOLOGY_STACK_EVALUATION.md) — Master stack matrix.
- [DESKTOP_UX_AND_INTERACTION_MODES.md](../13_UI_UX/DESKTOP_UX_AND_INTERACTION_MODES.md) — UI patterns rendered by this shell.
- [ACCESSIBILITY_AND_MULTIMODAL_DESIGN.md](../13_UI_UX/ACCESSIBILITY_AND_MULTIMODAL_DESIGN.md) — Reduced-motion & keyboard accessibility.
- [LEGACY_MAXX_AND_V1_CONTEXT.md](../01_Product_Foundation/LEGACY_MAXX_AND_V1_CONTEXT.md) — Distinguishes historical v1 overlap from current approval.
