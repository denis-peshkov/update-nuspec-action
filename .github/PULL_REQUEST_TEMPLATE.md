<!-- PR body: short narrative + minimal checklist. English only. -->

## Summary

<!-- What changed and why. Prefix the PR title with BREAKING: when needed. Add "Closes: #0000" if applicable. -->

Closes: #0000

---

## Changes

<!-- Numbered list; optional scope line at the end. -->

1. …
2. …

**Scope:** N files, ~N lines.

---

## Test plan

<!-- How you verified the change — check off before merge. -->

- [ ] New or updated tests cover the changed behavior
- [ ] `dotnet test UpdateNuspecTool.Tests/UpdateNuspecTool.Tests.csproj -c Release` — green locally (if .NET touched)
- [ ] `cd update-nuspec && cargo test` — green locally (if Rust touched)
- [ ] Manual check for Action / CLI / ADO path as applicable (e.g. empty vs grouped `<dependencies>`, dry-run)

---

## Risks / notes

<!-- Required for nuspec layout (flat/groups), packaging, or breaking changes. Otherwise write "N/A". -->

N/A

---

## Checklist

- [ ] There is no other open [pull request](https://github.com/denis-peshkov/update-nuspec-action/pulls) for the same fix or feature.
- [ ] **One PR = one feature or one fix** — no unrelated refactors or drive-by formatting.
- [ ] `.editorconfig` / Rust style respected; no secrets committed.
- [ ] If this PR changes user-facing behavior (CLI flags, Action inputs, nuspec sync rules), update [`README.md`](../README.md) and/or [`docs/`](../docs/) as needed.
- [ ] If this PR is breaking for consumers, update [`docs/BREAKING.md`](../docs/BREAKING.md) (sole breaking-change list) and prefix the **PR title** with `BREAKING:`.
- [ ] If this PR touches packaging (Chocolatey / Homebrew / GHCR / ADO VSIX), the risks are described above.

---

## AI assistance

- [ ] AI was used to generate or assist with this PR. *Describe briefly what AI helped with and what you manually verified.*

---

**License:** By opening this PR, you agree that contributions are under the [Apache License 2.0](../LICENSE.md).
