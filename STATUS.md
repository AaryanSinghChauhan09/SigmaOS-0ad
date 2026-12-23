# SigmaOS-0ad — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-0ad` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** real-time strategy game model.
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-0ad` · Version `0.1.0` · Kind `game_engine` · Category `Games`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** Compiles and passes AAA unit tests
- **Next Milestone:** Hardware and runtime integration
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 4 source file(s), 561 non-empty LOC, 1 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **Cargo Crates:** `serde`, `serde_json`
- **CI Workflows:** `ci.yml`, `component-ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-0ad.git` · Last Commit: `0289a12 (2026-12-08) docs: add AI-AGENT-STATUS.md (generated working/connection status + agent rules)` · Dirty Paths: 1

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** sigmaos-0ad
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present & Clean
- **Reverse Dependents (0):** None
- **Declared Dependencies (0, 0 unresolved):**
- None declared (`depends_on = []`).

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Gaming, Emulation & Real-Time Simulation)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** Proton / Wine & Lutris (isolated prefixes & runtime layers); RetroArch (libretro core abstraction & deterministic frames); Bevy ECS (data-oriented Entity-Component-System).

- Separate fixed-timestep simulation logic from variable-rate rendering and platform input backends.
- Isolate per-title runtime prefixes, save data, and shader caches cleanly under XDG directories.
- Avoid frame-time spikes by pre-allocating hot-path pools and streaming assets asynchronously.
- Include deterministic simulation tick and input-mapping regression tests.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Deliver declared next milestone: Hardware and runtime integration.

### 4.2 Architecture & Feature Roadmap (Gaming, Emulation & Real-Time Simulation)

1. Decouple fixed-timestep simulation from rendering/input backends with isolated XDG runtime prefixes (Proton/RetroArch/Bevy pattern).
2. Pre-allocate hot-path pools and add deterministic tick/input-mapping regression tests.
3. Integrate controller auto-detection and shader-cache management with SigmaOS desktop services.

### 4.3 Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-0ad` is a game component used by Debian-track desktop/gaming flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-0ad`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] 0ad runs on Debian trixie with Mesa/NVIDIA GPU drivers and Vulkan/OpenGL support.

### 4.4 Maintenance & R&D (Debian-like stability)

- Track Debian `0ad` stable releases and backport safe game-engine semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every 0ad feature vs. Debian package reference behavior, with exit-code fidelity notes.
- Regression watch: run 0ad tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible game-asset builds for deterministic desktop/gaming fixtures.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Hardware and runtime integration
- **Test evidence:** Compiles and passes AAA unit tests
- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
