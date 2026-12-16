# TO-DO (cross-release backlog)

**Id high-water:** C0 · H5 · M9 · L1

**Приоритет:** —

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
