# Changelog — update-nuspec-action

Published versions: [GitHub Releases](https://github.com/denis-peshkov/update-nuspec-action/releases).

---

## Unreleased

### Breaking

- Multi-TFM projects: empty or flat `<dependencies>` are rewritten as per-TFM `<group>` entries (C# tool and Rust CLI). Flat mode remains only for single-TFM. See [BREAKING.md](BREAKING.md#2x--300).

### Fixed

- Empty `<dependencies>` on multi-TFM no longer fills versions from a single TFM for the whole package (NU1605 / wrong Serilog-style versions).

### Documentation

- Initial docs scaffolding (`docs/CHANGELOG.md`, `docs/BREAKING.md`).
- LICENSE → `LICENSE.md`; Homebrew / CI docs updates.
