# Changelog — update-nuspec-action

Published versions: [GitHub Releases](https://github.com/denis-peshkov/update-nuspec-action/releases).

---

## v3.0.0 — 14 Dec 2026

### Breaking

- Multi-TFM projects: empty or legacy flat `<dependencies>` are rewritten as per-TFM `<group>` entries (C# tool and Rust CLI). Flat mode remains only for single-TFM. See [BREAKING.md](BREAKING.md#from-20155-to-300).

### Fixed

- Empty `<dependencies>` on multi-TFM no longer fills versions from a single TFM for the whole package (NU1605 / wrong package versions across TFMs).
- Distribution LICENSE symlinks retargeted to `LICENSE.md` (ADO VSIX + Chocolatey packaging).

### Changed

- `LICENSE` → Apache-2.0 `LICENSE.md`.
- SonarCloud CI uses Java 21 (`setup-java` + scanner javaExePath); removed `skipJreProvisioning`.
- GitHub issue/PR templates, Dependabot, and FUNDING adapted for this repository.
- `GitVersion.yml` `next-version` → `3.0.0`.

### Documentation

- Added `docs/BREAKING.md`, `docs/CHANGELOG.md`; README / CI / distribution docs updated for flat vs groups.

---

## Unreleased

_(empty)_
