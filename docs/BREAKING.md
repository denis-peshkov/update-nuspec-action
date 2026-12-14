# Breaking changes (NuGet consumers)

Breaking changes for **update-nuspec-action**, grouped by **from → to** package version.
Sections are **newest first** (top) → **oldest last** (bottom). When skipping releases, apply every intervening section **from oldest to newest** (bottom-up through the relevant range).

| Upgrade path | Section |
|---|---|
| `2.0.155` → `3.0.0+` | [From 2.0.155 to 3.0.0](#from-20155-to-300) |

Breaking-change details live **only** in this file. Release notes / package metadata should link here and must not duplicate the versioned sections.

---

## From 2.0.155 to 3.0.0

Release: [v3.0.0](https://github.com/denis-peshkov/update-nuspec-action/releases/tag/v3.0.0) ([PR #5](https://github.com/denis-peshkov/update-nuspec-action/pull/5)).

### Multi-TFM nuspec dependencies are always grouped

For projects with **two or more** target frameworks (`TargetFrameworks`), the tool no longer writes a **flat** `<dependencies>` list (one TFM’s packages applied to the whole package).

| Before (2.x) | After (3.0.0) |
|---|---|
| Empty `<dependencies>` → flat list from the **first** TFM | Empty or legacy flat → `<group targetFramework="…">` for **every** TFM |
| Flat list kept as flat even on multi-TFM | Flat list on multi-TFM is **rewritten** as groups |

**Single-TFM** projects (`TargetFramework` or one value in `TargetFrameworks`) still use a flat dependency list.

Consumers that relied on a flat multi-TFM nuspec (and hit NU1605 / wrong package versions across TFMs) should regenerate with 3.0.0 and expect grouped `<dependencies>`.
