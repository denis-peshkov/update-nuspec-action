Ниже — **проблемы внутри библиотеки**, по уровню критичности. Аудит по дельте ветки относительно базовой ветки (обычно `master`).

> **Версия:** `3.1.0` (closed) · **ветка:** `release/publish-fixes` · **база:** `origin/master` (`v3.0.165`) · **дата:** `2026-12-16`
>
> **Релиз (если есть):** https://github.com/denis-peshkov/update-nuspec-action/releases/tag/v3.1.0
>
> **Легенда:** ⬜ open · ✅ done · 🟨 partial / принято · ❌ blocker
>
> **Предыдущий план:** [`RELEASE-PLAN-3.0.0.md`](RELEASE-PLAN-3.0.0.md)
>
> Дельта: `origin/master...HEAD` — **5** коммитов · **4** файла · **+158 / −2**. Open C/H/M/L пустые.

**CodeRabbit:**
- не запускался. → все закрыты в этом плане.

**PR:** —

---

## Критично (безопасность)

---

## Высокий (логика / licensing / auth model)

---

## Средний (противоречия / баги контрактов)

---

## Низкий (техдолг / несогласованности)

---

## Принято (осознанный trade-off)

- ADO task: только `Node20_1` + `Node24` (без `Node16` / `Node10` — EOL у Microsoft; `Node22` handler не существует).
- `minimumAgentVersion: 4.248.0` — пол агента с `Node20_1`; старые агенты < 4.248.0 не получат task (авто-upgrade агента при наличии).

---

## Закрыто (проверено в коде)

| # | Суть |
|---|---|
| ✅ #H4 Chocolatey unpack on windows-latest | `stage-chocolatey-package.sh`: `unzip` → `tar` → PowerShell `Expand-Archive` (+ `cygpath`); фикс `unzip: command not found` на Git Bash |
| ✅ #M7 ADO Node24 dual handlers | `task.json` `execution`: `Node20_1` + `Node24`; агент выбирает newest available |
| ✅ #M8 ADO minimumAgentVersion 4.248.0 | С `3.218.0` → `4.248.0` (первый агент с `Node20_1`) |
| ✅ #H5 Chocolatey Expand-Archive CRC check | После extract: CRC32 exe vs zip entry (`python3`); fail если нет python3 / нет entry / mismatch — до SHA256/`choco pack` |
| ✅ #M9 PowerShell Expand-Archive path quoting | Пути через `CHOCO_ZIP_PATH` / `CHOCO_DEST_PATH` env + `$env:…` в `-Command`; без встраивания пути в текст команды |

---

## Что в библиотеке уже нормально

- Chocolatey pack по-прежнему на `windows-latest` с нативным `choco pack`.
- Linux staging по-прежнему использует `unzip`, если он есть.
- Core CLI / nuspec multi-TFM логика 3.0.x не затронута этой дельтой.

---

## Приоритет фиксов

_(пусто — релиз `3.1.0` опубликован; открытый backlog → [`TO-DO.md`](TO-DO.md).)_
