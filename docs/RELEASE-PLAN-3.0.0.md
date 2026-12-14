Ниже — **проблемы внутри библиотеки**, по уровню критичности. Аудит по дельте ветки относительно базовой ветки (обычно `master`).

> **Версия:** `3.0.0` · **ветка:** `release/multi-tfm-groups` · **база:** `origin/master` (`v2.0.155`) · **дата:** `2026-12-14`
>
> **Релиз (если есть):** https://github.com/denis-peshkov/update-nuspec-action/releases/tag/v3.0.0
>
> **Легенда:** ⬜ open · ✅ done · 🟨 partial / принято · ❌ blocker
>
> **Предыдущий план:** —
>
> Дельта: `origin/master...HEAD` — **3** коммита · **42** файлов · **+1539 / −351**. Open C/H/M/L: M1 (#M5).

**CodeRabbit:**
- не запускался. → Open: M1 (#M5)

**PR:** [#5](https://github.com/denis-peshkov/update-nuspec-action/pull/5) (`BREAKING:` multi-TFM nuspec groups; GitHub templates for this repo (3.0.0)).

---

## Критично (безопасность)

---

## Высокий (логика / licensing / auth model)

---

## Средний (противоречия / баги контрактов)

### M5. Flat→groups: deleted из flat baseline не в отчёте
⬜ Ветка multi-TFM (legacy flat) зовёт `sync_dependency_groups` от **пустых** groups → в отчёте только Added per TFM; `flat_comparison` остаётся `None`. Пакеты из flat, которых нет в PackageReference (напр. `Old.Package`), в dry-run/write **не** попадают в Deleted, хотя из nuspec уходят. Нужно учесть removals с flat baseline; per-TFM compare groups сохранить. Тот же gap в C# `NuspecProcessorHelper`.

---

## Низкий (техдолг / несогласованности)

---

## Принято (осознанный trade-off)

- Flat `<dependencies>` остаётся только для **single-TFM**; multi-TFM всегда groups (даже если в nuspec был flat или пустой блок).
- LICENSE в репо — Apache-2.0 как `LICENSE.md`; packaging (ADO/Chocolatey) ссылается на него через симлинки `license.md` / `LICENSE.txt`.

---

## Закрыто (проверено в коде)

| # | Суть |
|---|---|
| ✅ #H1 Multi-TFM always groups | Empty/legacy flat на 2+ TFM → `<group>` per TFM; C# + Rust; тесты empty/flat/dry-run |
| ✅ #H2 Sonar Java 21 | CI: `setup-java` 21 + `javaExePath`; убран `skipJreProvisioning` |
| ✅ #M1 LICENSE.md + packaging symlinks | `LICENSE` → `LICENSE.md`; ADO/Chocolatey symlinks на `LICENSE.md` |
| ✅ #M2 GitHub templates / Dependabot | ISSUE_TEMPLATE, PR template, FUNDING, Dependabot под этот репо |
| ✅ #M3 GitVersion next-version 3.0.0 | `GitVersion.yml` bump для major |
| ✅ #L1 Docs BREAKING/CHANGELOG | Scaffold + consumer notes для multi-TFM |
| ✅ #M4 Cargo.toml version rewrite always | Dismissed: CI rewrite + cargo build на всех refs; риск invalid SemVer (leading zeros в feature labels) принят — publish-ветки дают валидный preview; не чиним в 3.0.0 |
| ✅ #L2 Dependabot github-actions dirs | Dismissed: `directory: /` без `/.github/actions/*`; пины в composite не обновляются — принято для 3.0.0 |
| ✅ #L3 Dependabot `/.cursor/triage` | Dismissed: npm-entry без tracked `package.json` — принято для 3.0.0 |
| ✅ #L4 PR template relative links | Dismissed: `../` в checklist/license — битые в теле PR; не чиним в 3.0.0 |
| ✅ #H3 Cargo/Homebrew license Apache-2.0 | `Cargo.toml` + оба Homebrew `.rb`: MIT → `Apache-2.0` |
| ✅ #L5 get/set-cursor-local.sh +x vs Usage | Dismissed: `./` в Usage при git `100644` — принято для 3.0.0 |

---

## Что в библиотеке уже нормально

- Existing `<group targetFramework="…">` sync per TFM без регрессии (`Cross.Messaging` fixtures).
- Single-TFM по-прежнему пишет flat list.
- Dry-run не пишет nuspec при создании groups.
- Unit tests: .NET 98 + Rust 64 locally; CI Test job зелёный после Java 21.

---

## Приоритет фиксов

1. **M5** — flat→groups: репортить Deleted с flat baseline (Rust + C#, dry-run и write).

Кросс-релизная очередь: [`TO-DO.md`](TO-DO.md).
