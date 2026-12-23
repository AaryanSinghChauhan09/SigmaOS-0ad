# SigmaOS-0ad Component Wiki

real-time strategy game model

## Component contract

- **Provides:** `sigmaos-0ad`
- **Maturity:** Implemented
- **Language:** rust

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

- Run the build/test/lint gates documented in `AGENTS.md` and `README.md`
  before committing (e.g. `cargo build`, `cargo test`,
  `cargo clippy -- -D warnings`, `cargo fmt --check` for Rust crates).
- Agents must read `.agents/skills/sigmaos-0ad-maintenance/SKILL.md` before changing code, tests, manifests, or docs.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-0ad` is a game component used by Debian-track desktop/gaming flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-0ad`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] 0ad runs on Debian trixie with Mesa/NVIDIA GPU drivers and Vulkan/OpenGL support.

## Maintenance & R&D (Debian-like stability)

- Track Debian `0ad` stable releases and backport safe game-engine semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every 0ad feature vs. Debian package reference behavior, with exit-code fidelity notes.
- Regression watch: run 0ad tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible game-asset builds for deterministic desktop/gaming fixtures.

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation status is established from the component repository's source, CI, and release evidence.*
