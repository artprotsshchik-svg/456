# WORKFLOW.md — Первоочередной алгоритм работы над миграцией

Этот документ задаёт обязательный порядок действий для каждой задачи из `migration/TASKS.md`. После выполнения каждого пункта/подпункта статус фиксируется прямо здесь (в разделе текущего прогона) и в `migration/TASKS.md` / `migration/STATE.md`, после чего сразу начинается следующий пункт — до тех пор, пока не возникнут вопросы или неясность.

---

## Алгоритм выполнения одной задачи

1. **Изучение контекста**
   - Прочитать `migration/CONTRACT.md`, `migration/STATE.md` и следующую задачу (`status = todo` с выполненными зависимостями) в `migration/TASKS.md`.
   - Прочитать исходный фрагмент TS-файла (строго по диапазону из `TASKS.md`) и привязанные тесты из `src/game/logic.test.ts`.
   - Проверить зависимости в уже портированных модулях `core/src/**`.

2. **Проверка на неясности и неточности**
   - Если обнаружена несовместимость с `CONTRACT.md`, неоднозначность типов, отсутствие нужной зависимости или противоречие между TS-кодом и тестами — **остановиться**, зафиксировать в разделе `Вопросы / неясности` и задать вопрос пользователю.
   - Если всё однозначно — переходить к реализации.

3. **Реализация 1:1 в Rust (`core/src/**`)**
   - Портировать типы, константы, формулы, порядок вычислений и граничные случаи 1:1.
   - Странное поведение TS сохранять и помечать `// TS-QUIRK: ...`.
   - Не использовать `todo!()`, `unimplemented!()`, `unwrap()` на внешних данных, а также `bevy`/графику в `core`.
   - Для `serde` сохранять точную JSON-совместимость (`#[serde(rename_all = "camelCase")]` / `#[serde(rename = "...")]`).

4. **Перенос тестов в `#[cfg(test)]`**
   - Перенести все привязанные тесты из `src/game/logic.test.ts` в `#[cfg(test)]` целевого модуля с сохранением названий (в `snake_case`) и ожидаемых значений.

5. **Проверка компилятором и аудит**
   - Выполнить `cargo build -p roymed_core` и `cargo test -p roymed_core`; исправить все ошибки и предупреждения.
   - Дополнительно перечитать код на: заимствования/время жизни, несовпадения числовых типов, мёртвый код, соответствие JSON-полей каталогам `core/data/catalog/*.json` и TS-сейвам.
   - Утверждать «проверено cargo» можно только после успешного прогона команд выше.

6. **Фиксация состояния**
   - Обновить `migration/TASKS.md` (`todo` → `done`).
   - Обновить `migration/STATE.md`: добавить задачу в `Сделано` с пометкой `*(не проверено cargo)*`, перечислить новые `pub`-сигнатуры, зафиксировать решения и отличия от TS.
   - Отметить завершение в журнале ниже и перейти к следующему пункту.

---

## Журнал выполнения по очереди

- [x] `SCAFFOLD` *(не проверено cargo)*
- [x] `CAT-EXPORT` *(проверено в Node/`tsx`)*
- [x] `CORE-RANDOM` *(не проверено cargo)*
- [x] `CORE-ERRORS` *(не проверено cargo)*
- [x] `TYPES-1` *(не проверено cargo)* — перенос `src/game/types.ts` (L1–560)
- [x] `TYPES-2` *(не проверено cargo)* — перенос `src/game/types.ts` (L561–1125)
- [x] `TYPES-3` *(не проверено cargo)* — перенос `src/game/types.ts` (L1126–1696)
- [x] `CAT-RUST` *(не проверено cargo)* — загрузчик JSON каталогов + 2 функции + тесты
- [x] Этап 2 (`SYS-*`) — системы логики в порядке `TASKS.md`
  - [x] `SYS-REALTIME` (`src/game/systems/realtime.ts`) *(не проверено cargo)*
  - [x] `SYS-FORMAT` (`src/game/systems/format.ts`) *(не проверено cargo)*
  - [x] `SYS-BUFFS` (`src/game/systems/buffs.ts`) *(не проверено cargo)*
  - [x] `SYS-WORLD` (`src/game/systems/world.ts`) *(не проверено cargo)*
  - [x] `SYS-ITEMS` (`src/game/systems/items.ts`) *(не проверено cargo)*
  - [x] `SYS-BADGES` (`src/game/systems/badges.ts`) *(не проверено cargo)*
  - [x] `SYS-STICKERS` (`src/game/systems/stickers.ts`) *(не проверено cargo)*
  - [x] `SYS-META` (`src/game/systems/meta.ts`) *(не проверено cargo)*
  - [x] `SYS-BEEQUIPS-1` (`src/game/systems/beequips.ts` L1–399) *(не проверено cargo)*
  - [x] `SYS-BEEQUIPS-2` (`src/game/systems/beequips.ts` L400–607) *(не проверено cargo)*
  - [x] `SYS-BEES-1` (`src/game/systems/bees.ts` L1–589) *(не проверено cargo)*
  - [x] `SYS-BEES-2` (`src/game/systems/bees.ts` L590–1140) *(не проверено cargo)*
  - [x] `SYS-CRAFTING` (`src/game/systems/crafting.ts` L1–263) *(не проверено cargo)*
  - [x] `SYS-PLANTERS` (`src/game/systems/planters.ts` L1–540) *(не проверено cargo)*
  - [x] `SYS-AMULETS-1`, `SYS-AMULETS-2` (`src/game/systems/amulets.ts` L1–682) *(не проверено cargo)*
  - [x] `SYS-ROBO-1`, `SYS-ROBO-2` (`src/game/systems/roboChallenge.ts` L1–865) *(не проверено cargo)*
  - [x] `SYS-ECONOMY-1` (`src/game/systems/economy.ts` L598–1039 + L1282–1329) *(не проверено cargo)*
  - [x] `SYS-WIND-SHRINE` (`src/game/systems/windShrine.ts` L1–448) *(не проверено cargo)*
  - [x] `SYS-ECONOMY-2` (`src/game/systems/economy.ts` L106–597) *(не проверено cargo)*
  - [x] `SYS-ECONOMY-3` (`src/game/systems/economy.ts` L1040–1281 + L1330–1383) *(не проверено cargo)*
  - [x] `SYS-COMBAT` (`src/game/systems/combat.ts` L1–188) *(не проверено cargo)*
  - [x] `SYS-EVENTS-1`, `SYS-EVENTS-2` (`src/game/systems/events.ts` L1–640) *(не проверено cargo)*
  - [x] `SYS-MINIGAMES` (`src/game/systems/minigames.ts` L1–359) *(не проверено cargo)*
  - [x] `SYS-SAVE-1`, `SYS-SAVE-2` (`src/game/systems/save.ts` L1–1103) *(не проверено cargo)*
  - [x] `CORE-LOGIC-FACADE` (`src/game/logic.ts` + `scripts/sim.ts`) *(не проверено cargo)*
- [x] Этап 3 (`SIM-*`) — детерминированная симуляция мира в порядке `TASKS.md`
  - [x] `SIM-CTX` (`src/game/engine/EngineContext.ts` L1–123) *(не проверено cargo)*
  - [x] `SIM-SPRINKLER` (`src/game/engine/SprinklerController.ts` L1–168) *(не проверено cargo)*
  - [x] `SIM-TOKEN` (`src/game/engine/TokenController.ts` L1–597) *(не проверено cargo)*
  - [x] `SIM-SWARM-1` (`src/game/engine/BeeSwarmController.ts` L1–520) *(не проверено cargo)*
  - [x] `SIM-SWARM-2` (`src/game/engine/BeeSwarmController.ts` L521–1038) *(не проверено cargo)*
  - [x] `SIM-MOBS-1` (`src/game/engine/MobBossController.ts` L1–600) *(не проверено cargo)*
  - [x] `SIM-MOBS-2` (`src/game/engine/MobBossController.ts` L601–1204) *(не проверено cargo)*
  - [x] `SIM-EVENTS-1` (`src/game/engine/WorldEventController.ts` L1–550) *(не проверено cargo)*
  - [x] `SIM-EVENTS-2` (`src/game/engine/WorldEventController.ts` L551–1100) *(не проверено cargo)*
  - [x] `SIM-EVENTS-3` (`src/game/engine/WorldEventController.ts` L1101–1652) *(не проверено cargo)*
  - [x] `SIM-ENGINE-1` .. `SIM-ENGINE-6` (`src/game/engine.ts` L1–3347) *(проверено cargo в архиве)*
- [x] Этап 4 (`GAME-*`) — презентация и 3D-рендер на Bevy
  - [x] `GAME-SCAFFOLD` (`Cargo.toml`, `game/Cargo.toml`, `game/src/{lib,main,app}.rs`) *(не проверено cargo)*
  - [x] `GAME-THEME` (`src/game/theme.ts` L1–323 → `game/src/theme.rs`) *(не проверено cargo)*
  - [x] `GAME-AUDIO` (`src/game/audio.ts` L1–320 → `game/src/audio.rs`) *(не проверено cargo)*
  - [x] `GAME-RENDER-TYPES` (`src/game/render/types.ts` L1–436 → `game/src/render/{mod,types}.rs`) *(не проверено cargo)*
  - [x] `GAME-RENDER-FLOWERS-1`, `GAME-RENDER-FLOWERS-2` (`src/game/render/flowers.ts` L1–1013 → `game/src/render/{mesh_builder,flowers}.rs`) *(не проверено cargo)*
  - [x] `GAME-RENDER-EFFECTS-1` .. `GAME-RENDER-EFFECTS-3` (`src/game/render/effects.ts` L1–1491 → `game/src/render/effects.rs`) *(не проверено cargo)*
  - [x] `GAME-RENDER-CHARS-1` .. `GAME-RENDER-CHARS-5` (`src/game/render/characters.ts` L1–2543 → `game/src/render/characters.rs`) *(не проверено cargo)*
  - [x] `GAME-RENDER-WORLD-1` .. `GAME-RENDER-WORLD-5` (`src/game/render/world.ts` L1–2836 → `game/src/render/world.rs`) *(не проверено cargo)*
  - [x] `GAME-UI-1` .. `GAME-UI-4` (полный `bevy_ui` HUD/Title/Pause/Drawer/Modals → `game/src/ui/*.rs` + интеграция в `game/src/{lib,app}.rs`) *(не проверено cargo)*

---

## Вопросы / неясности

Закрыты (см. `CONTRACT.md`, раздел «Решения по Этапу 4»): версия Bevy, формат 3D, аудио, UI.

Ранее `cargo build` и `cargo test -p roymed_core` проходили в среде с Rust (`rustc 1.97`, 107 тестов в `roymed_core`). В текущем контейнере AI Studio утилиты `cargo`/`rustc` отсутствуют, поэтому весь Этап 4 (`roymed_game`) завершён со статусом *(не проверено cargo)* и требует прогона `cargo build -p roymed_game && cargo test -p roymed_game` в среде с установленным Rust toolchain.
