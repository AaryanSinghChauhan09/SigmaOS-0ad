# SigmaOS-0ad

real-time strategy game model.

## Overview

`SigmaOS-0ad` — real-time strategy game model. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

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

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
