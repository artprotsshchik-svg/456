# Прогресс разработки «Рой и Мёд»

## Задачи
- [x] A1 — WorkshopDrawer → Магазин → «Рюкзак»: удалена дублирующая полоска «Текущая вместимость…» (и неиспользуемая локальная переменная)
- [x] A2 — Читаемость GUI и семантические цвета в src/index.css (добавлены токены `--ui-text`, `--ui-text-muted`, `--ui-accent`, `--ui-success`, `--ui-danger`, `--ui-card-bg`, `--ui-card-border`, `--ui-disabled-*`; обновлены EggHatchModal, PauseModal, HivePanel, BeeInspectorPanel, HudOverlay, WorldMapPanel, MemoryMatchModal, WorkshopDrawer)
- [x] A3 — Размер меню WorkshopDrawer (`max-w-[760px]` с адаптивной защитой при открытом BeeInspectorPanel) и крупные 5-колоночные соты Роя с `BeeAvatarIcon` (`w-11..14`), крупным уровнем и слотами
- [x] A4 — Баффы в 3 ряда слева сверху (`CircularBuffBadge` с кольцевым прогрессом и тултипом `shortDesc`, сетка до 3 рядов в `HudOverlay`)
- [x] A5 — Крупные и контрастные бейджи (увеличены и усилены бейджи вкладок `HudOverlay`/`WorkshopDrawer`, бейдж карты, слоты/ключи/счётчики хотбара `1–0` и `top-banner`/бейдж босса)
- [x] A6 — Настройка «Управление кликом мыши» (`clickToMove` в `GameSaveState`, сохранение с дефолтом `false`, тумблер в `PauseModal` и проверка в `SwarmCanvasEngine`)
- [x] A7 — Единая формула `getBackpackCapacity` с учётом активных баффов (`isBackpackFull`, `addPollen`, `addColoredPollenBatch`, `emitHudSnapshot`) + тест в `logic.test.ts`
- [x] B1 — Переработка `WorldMapPanel` (крупный SVG 680×620, переключаемые слои ярусов/боссов, цветные маркеры, туман и цепи закрытых зон/полей)
- [x] B2 — Мир (canvas): drawLockedFieldOverlays для закрытых полей (туман, перекрёстные цепи, замок и табличка порога пчёл)
- [x] B3 — Декор карты в generateWorldChunkBgCanvas + вынос hash2D в src/game/random.ts (трава/кусты/камни/бревна/ели по биомам запекаются в чанк; тест детерминизма hash2D)
- [x] C1 — Баланс героя: PLAYER_BASE_SPEED ≈ 270 и PLAYER_SWING_YIELD_MULT = 0.7 (именованные константы, computeToolSwingPower, тест)
- [x] C2 — Баланс и ИИ пчёл (BEE_BASE_SPEED, замедление при конвертации ×0.5, редкие атаки)
- [x] C3 — ИИ мобов и боссов (цикл преследование→телеграф→рывок→откат, упреждение, attackStyle)
- [x] C4 — Уровень мобов и боссов от прогресса (getProgressPower, getMobLevel) + тесты
- [x] D1 — Амулеты с боссов (расширение существующей системы amulets: Панцирный амулет shell, rollBossAmuletDrop/resolveBossAmuletDrop, броня defenseBonus и модалка AmuletDropModal)
- [x] D2 — Плантеры (проверка и расширение существующих planters: бонус пыльцы поля `getPlanterFieldBonusMult`, возврат `reclaimPlanter`, выбор открытого поля в UI, подсказка `[E]` в `HudOverlay` и помощь пчёл в росте)
- [x] D3 — Блендер в мире на площади улья + модалка BlenderModal + craftRecipe (`BLENDER_STATION_POS`, `drawBlenderStation`, подсказка/клик `[E]`, `BlenderModal`, экспорт `craftRecipe`)
- [x] D4 — Стикеры (расширение существующих stickers: покупка в Магазин → Товары за билеты: `STICKER_TICKET_COST_BY_RARITY`, `getStickerTicketPrice`, `buyStickerWithTickets` и витрина в `Магазин → Товары`)
- [x] E1 — Расширение карты (`WORLD_HALF_SIZE = 5400`, центры всех 17 полей, 7 боссов, `WIND_SHRINE_POS` и `ROAD_SEGMENTS` раздвинуты ×1.25 при сохранении `HIVE_PLAZA`, размеров полей и ширины дорог, обновлены биомные пороги декора и тесты границ/дорог)

## Реестр
*(обновляется по мере выполнения подпунктов)*
- `SAVE_VERSION = 10` → `src/game/systems/save.ts` → текущая версия формата сохранений проекта (сохранена вместо устаревшего числа 4 из шаблона).
- `--ui-text`, `--ui-text-muted`, `--ui-accent`, `--ui-success`, `--ui-danger`, `--ui-card-bg`, `--ui-card-border`, `--ui-disabled-bg`, `--ui-disabled-text`, `--ui-disabled-border` → `src/index.css` → семантические высококонтрастные CSS-токены палитры интерфейса.
- Расширение `WorkshopDrawer` (`max-w-[760px]` / `lg:w-[min(740px,calc(100%-520px))]` при открытом инспекторе) и крупные 5-колоночные соты `HivePanel` с увеличенным `BeeAvatarIcon` → `src/components/WorkshopDrawer.tsx`, `src/components/HivePanel.tsx`.
- `CircularBuffBadge` (проп `shortDesc?`, кольцевой индикатор, всплывающее описание) и сетка `grid-rows-1..3` в `HudOverlay` (`data-testid="hud-buffs"`) → `src/components/Icons.tsx`, `src/components/HudOverlay.tsx`.
- Крупные высококонтрастные бейджи меню, карты, слотов хотбара (`1–0`) и `top-banner` → `src/components/HudOverlay.tsx`, `src/components/WorkshopDrawer.tsx`.
- `clickToMove?: boolean` → `src/game/types.ts`, `src/game/systems/save.ts`, `src/game/engine.ts`, `src/components/PauseModal.tsx`, `src/App.tsx` → настройка перемещения героя по клику мыши (по умолчанию выключена).
- Согласование `isBackpackFull`, `addPollen`, `addColoredPollenBatch` с `buffs` / `nowSec` и `getBackpackCapacity` в `emitHudSnapshot` → `src/game/systems/economy.ts`, `src/game/engine.ts`, `src/game/engine/*Controller.ts`.
- Крупный SVG карты горы `WorldMapPanel` (`MAP_W=680`, `MAP_H=620`, туман/цепи на закрытых полях, переключатели «Ярусы»/«Боссы») → `src/components/WorldMapPanel.tsx`.
- `drawLockedFieldOverlays` → `src/game/render/world.ts`, `src/game/engine.ts` → оверлей тумана, перекрёстных цепей и таблички «Нужно N пчёл (−X)» на закрытых полях в Canvas.
- `hash2D` + биомный декор чанков (`isClearDecorSpot`, кусты/камни/цветы/брёвна/альпийские ели) → `src/game/random.ts`, `src/game/render/world.ts`, `src/game/engine.ts`, `src/game/logic.test.ts`.
- `PLAYER_BASE_SPEED`, `PLAYER_CLICK_SPEED_MULT`, `PLAYER_SWING_YIELD_MULT`, `computeToolSwingPower` → `src/game/catalog/constants.ts`, `src/game/systems/economy.ts`, `src/game/engine.ts`, `src/game/logic.test.ts`.
- `BEE_BASE_SPEED`, `BEE_CONVERT_SPEED_MULT`, `BEE_BASE_ATTACK_COOLDOWN` → `src/game/catalog/constants.ts`, `src/game/engine/BeeSwarmController.ts`, `src/game/logic.test.ts`.
- `EntityAttackStyle`, `CombatAiState`, `computeLeadAimTarget`, машина состояний мобов/боссов `patrol→chase→telegraph→dash→recover` → `src/game/types.ts`, `src/game/catalog/entities.ts`, `src/game/render/types.ts`, `src/game/systems/combat.ts`, `src/game/engine/MobBossController.ts`, `src/game/render/characters.ts`.
- `getProgressPower`, `getMobLevel`, `getBossDynamicLevel`, `getScaledMobStats` → `src/game/systems/combat.ts`, `src/game/engine/MobBossController.ts`, `src/game/render/characters.ts`, `src/game/logic.test.ts`.
- `'shell'` в `AmuletKind` + `SHELL_AMULET_TIERS`, `BossAmuletDropOffer`, `rollBossAmuletDrop`, `resolveBossAmuletDrop`, `AmuletDropModal` → `src/game/types.ts`, `src/game/catalog/amulets.ts`, `src/game/systems/amulets.ts`, `src/game/engine/MobBossController.ts`, `src/components/AmuletDropModal.tsx`, `src/components/WorkshopDrawer.tsx`, `src/App.tsx`, `src/game/logic.test.ts` → выпадение амулетов с боссов с броней (`defenseBonus`) и модалкой выбора нового/текущего амулета.
- `getPlanterFieldBonusMult`, `reclaimPlanter`, `HudSnapshot.nearReadyPlanter`, кнопка сбора `[E]` и удалённая посадка/снятие в `WorkshopDrawer` → `src/game/systems/planters.ts`, `src/game/types.ts`, `src/game/engine.ts`, `src/components/HudOverlay.tsx`, `src/components/WorkshopDrawer.tsx`, `src/App.tsx`, `src/game/logic.test.ts` → плантаторы дают пассивный бонус пыльцы поля, ускоряются от сбора пчёл и могут сниматься или высаживаться на свободное поле.
- `BLENDER_STATION_POS`, `craftRecipe`, `drawBlenderStation`, `HudSnapshot.nearBlender`, `BlenderModal` → `src/game/catalog/constants.ts`, `src/game/systems/crafting.ts`, `src/game/render/world.ts`, `src/game/types.ts`, `src/game/engine.ts`, `src/components/HudOverlay.tsx`, `src/components/BlenderModal.tsx`, `src/App.tsx`, `src/game/logic.test.ts` → интерактивная станция блендера на площади улья с крафтом и сбором по `[E]`/клику.
- `STICKER_TICKET_COST_BY_RARITY`, `getStickerTicketPrice`, `buyStickerWithTickets`, витрина стикеров в `Магазин → Товары` → `src/game/catalog/stickers.ts`, `src/game/systems/stickers.ts`, `src/game/types.ts`, `src/components/WorkshopDrawer.tsx`, `src/App.tsx`, `src/game/logic.test.ts` → покупка любых коллекционных стикеров за билеты напрямую из вкладки «Товары».
- `WORLD_HALF_SIZE = 5400`, масштабирование ×1.25 центров `FIELDS`, `BOSSES`, `WIND_SHRINE_POS`, `ROAD_SEGMENTS` (без растяжения ширины дорог и с сохранением `HIVE_PLAZA`), обновление `isClearDecorSpot`/биомных порогов (`-2190`/`1375`) и теста границ/пересечений дорог → `src/game/catalog/constants.ts`, `src/game/catalog/world.ts`, `src/game/catalog/entities.ts`, `src/game/catalog/windShrine.ts`, `src/game/render/world.ts`, `src/game/logic.test.ts`.

## Допущения
1. В проекте уже реализованы `SAVE_VERSION = 10`, скрипт `"test": "tsx --test src/game/logic.test.ts"` в `package.json`, а также системы амулетов, плантаторов, блендера и стикеров (`src/game/systems/{amulets,planters,crafting,stickers}.ts`). Согласно правилу не ломать сейвы и расширять существующие модули, текущая `SAVE_VERSION = 10` сохраняется, а задачи D1–D4 будут расширять уже имеющиеся модули и UI.
2. Повторные упоминания «медведи/квесты» в ТЗ учитывают текущее состояние проекта (медведи-квестодатели ранее были удалены из проекта; проверим перед правками в A2/B1/B3/D3, чтобы не ломать существующую логику и не выдумывать удалённые сущности, либо оставим опциональные слоты совместимыми).
3. Все подписи и элементы интерфейса — строго на русском языке.
