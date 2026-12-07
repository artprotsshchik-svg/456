# TASKS.md — Очередь задач переноса «Рой и Мёд» на Rust

Статусы: `done` | `in_progress` | `todo` | `blocked`  
Крейты: `core` (`roymed_core`, без Bevy и графики), `tools` (скрипты выгрузки), `game` (`roymed_game`, Bevy 3D, позже).

---

## Этап 0. Каркас и выгрузка каталогов

| ID | Крейт | Файл TS (диапазон строк) | Зависимости | Статус | Привязанные тесты (`src/game/logic.test.ts`) |
|---|---|---|---|---|---|
| `SCAFFOLD` | `core` | `Cargo.toml`, `core/Cargo.toml`, `core/src/lib.rs` | — | `done` | `workspace_scaffold_smoke` (Rust) |
| `CAT-EXPORT` | `tools` | `src/game/catalog/*.ts` (14 файлов), `src/game/catalog/index.ts`, `src/game/catalog.ts`, `ROAD_SEGMENTS` геометрия из `src/game/render/world.ts` | `SCAFFOLD` | `done` | — (генерирует `core/data/catalog/*.json` для `CAT-RUST`) |

---

## Этап 1. Базовые типы, RNG и каталоги (`core`)

| ID | Крейт | Файл TS (диапазон строк) | Зависимости | Статус | Привязанные тесты (`src/game/logic.test.ts`) |
|---|---|---|---|---|---|
| `CORE-RANDOM` | `core` | `src/game/random.ts` (L1–9) | `SCAFFOLD` | `done` | L2797 `hash2D is deterministic and bounded in [0, 1)` |
| `CORE-ERRORS` | `core` | Базовый `CoreError` (`thiserror`) + helper `js_round` | `SCAFFOLD` | `done` | — |
| `TYPES-1` | `core` | `src/game/types.ts` (часть 1/3, L1–560: пчёлы, яйца, экипировка, пыльца, поля, баффы, мобы/боссы, статы) | `SCAFFOLD` | `done` | — |
| `TYPES-2` | `core` | `src/game/types.ts` (часть 2/3, L561–1125: броня/сеты, `ItemId`, плантаторы, нектары, блендер, события, миниигры, биквипы, значки, амулеты) | `TYPES-1` | `done` | — |
| `TYPES-3` | `core` | `src/game/types.ts` (часть 3/3, L1126–1696: Robo Challenge, стикеры, Wind Shrine, `GameSaveState`, `HudSnapshot`, мета-прогрессия) | `TYPES-2` | `done` | — |
| `CAT-RUST` | `core` | Загрузчик JSON каталогов (`core/data/catalog/*.json`) + `src/game/catalog/stickers.ts` (`getStickerTicketPrice`) + `src/game/catalog/amulets.ts` (`getMoonAmuletHoneyCost`) + реэкспорты `src/game/catalog/index.ts`, `src/game/catalog.ts` | `CAT-EXPORT`, `TYPES-3`, `CORE-ERRORS` | `done` | L415 `catalog includes 18 regular bee species...`; L544 `world contains all 17 BSS fields...`; L1085 `Phase 1 catalog covers 9 mobs, 7 bosses...`; L1158 `Phase 2 catalog covers 5 nectars...`; L1859 (каталоги 16 tools/10 backpacks/5 guards/4 sets); L1946 (Robo/Drive каталоги); L2700 (`tool layerBreak`, `mob loot/sticker pools`); L2816 `C1 hero balance...`; L2822 `C2 bee balance...`; L2828 `C3 mob/boss attackStyle...`; L2987 `D3 world Blender station sits inside HIVE_PLAZA...`; L3039 `E1 expanded world keeps HIVE_PLAZA centered...`; L3073 `J1/J2 expanded mountain_top...`; L3229 `L2/L3 economy & progression invariants` (часть каталогов) |

---

## Этап 2. Системы логики (`src/game/systems/*` → `core`)

| ID | Крейт | Файл TS (диапазон строк) | Зависимости | Статус | Привязанные тесты (`src/game/logic.test.ts`) |
|---|---|---|---|---|---|
| `SYS-REALTIME` | `core` | `src/game/systems/realtime.ts` (L1–45) | `CORE-ERRORS` | `done` | L982 `Phase 0 unified ItemId inventory syncs legacy containers and handles realtime helpers` (realtime-часть) |
| `SYS-FORMAT` | `core` | `src/game/systems/format.ts` (L1–10) | `CORE-ERRORS` | `done` | — |
| `SYS-BUFFS` | `core` | `src/game/systems/buffs.ts` (L1–147) | `CAT-RUST` | `done` | L523 `all 9 stacking buff tokens and crit stats compute cleanly` (баффы); L3172 `K2/K3 per-stack buff timers expire individually, inspire stays x2 with extended duration, and descriptions match constants` |
| `SYS-WORLD` | `core` | `src/game/systems/world.ts` (L1–176) | `CAT-RUST` | `done` | L544 `world contains all 17 BSS fields...`; L630 `field gates check hive bee count against BSS thresholds 5/10/15/25/35`; L663 `field discovery, synergies, and special flowers behave consistently` (discovery/flowers); L2628 `Step 2 Mountain Map: gates, field teleport, and zone tiers` |
| `SYS-ITEMS` | `core` | `src/game/systems/items.ts` (L1–567) | `CAT-RUST`, `SYS-REALTIME` | `done` | L699 `ticket consumables buy, consume...`; L982 `Phase 0 unified ItemId inventory...`; L1310 `Phase 2 blender crafting and usable boost items...` (useBoostItem); L1447 (special shop); L1742 `Phase 4 items & crafting: smooth_dice, loaded_dice, super_smoothie...` (items/hotbar) |
| `SYS-BADGES` | `core` | `src/game/systems/badges.ts` (L1–238) | `CAT-RUST`, `SYS-ITEMS` | `done` | L1666 `Phase 4 badges: progression Кадет -> Грандмастер, claim rewards, permanent bonuses...` |
| `SYS-STICKERS` | `core` | `src/game/systems/stickers.ts` (L1–271) | `CAT-RUST` | `done` | L2167 `Phase 6 Stickers & Sticker Stack grant rewards, +0.7% global pollen per sticker, and deterministic drops`; L3015 `D4 sticker shop buys stickers with tickets and feeds into Sticker Stack bonuses` |
| `SYS-META` | `core` | `src/game/systems/meta.ts` (L1–298) | `CAT-RUST`, `SYS-ITEMS` | `done` | L2402 `Phase 8 Mastery Ranks, 15 Meta Milestones, Collection Index...` (meta-часть) |
| `SYS-BEEQUIPS-1` | `core` | `src/game/systems/beequips.ts` (часть 1/2, L1–399: роллы, покупка биквипов и восков, совместимость, экипировка, `applyWaxToBeequip`) | `CAT-RUST`, `SYS-ITEMS` | `done` | L1551 `Phase 4 beequips: purchase, compatibility checks, equip replacement, 5 waxes, and bonuses` |
| `SYS-BEEQUIPS-2` | `core` | `src/game/systems/beequips.ts` (часть 2/2, L400–607: множители на пчелу/улей, форматирование, `sortBeequips`) | `SYS-BEEQUIPS-1` | `done` | L1551 (бонусы биквипов); L1859 `Phase 5 gear & beequips... beequip rolls, swirled reroll, capacity 24, and sortBeequips` |
| `SYS-BEES-1` | `core` | `src/game/systems/bees.ts` (часть 1/2, L1–589: `getGiftedBonuses`, Tabby Love, слоты улья `10x10`, цены и ролл яиц, ивентовые пчёлы, покупка/вылупление) | `CAT-RUST`, `SYS-ITEMS` | `done` | L415 `catalog includes 18 regular bee species...`; L447 `5 egg types roll rarities by probability, scale price, and respect 10..100 hive slots`; L903 `Phase 0 gifted bonuses cover all 18 species...`; L2700 `10x10 moveBeeToHiveSlot...` |
| `SYS-BEES-2` | `core` | `src/game/systems/bees.ts` (часть 2/2, L590–1140: вылупление из инвентаря, XP/угощения/Star Treat, желе и авто-желе, swap, Neonberry/Bitterberry мутации, синергии) | `SYS-BEES-1` | `done` | L492 `treats level bees from 1 to 25 and star treats grant Gifted glow & bonus`; L663 (синергии); L1377 `Phase 3 jellies, neonberry, and bitterberry transform species and roll/preserve bee mutations`; L2545 `Step 1 Hive: swapHiveBees & autoTransformBeeWithJelly` |
| `SYS-CRAFTING` | `core` | `src/game/systems/crafting.ts` (L1–263) | `CAT-RUST`, `SYS-BEES-1`, `SYS-ITEMS`, `SYS-REALTIME` | `done` | L1310 `Phase 2 blender crafting...`; L1742 `...timed blender queue...`; L2987 `D3 world Blender station... craftRecipe queues & completes` |
| `SYS-PLANTERS` | `core` | `src/game/systems/planters.ts` (L1–540) | `CAT-RUST`, `SYS-CRAFTING`, `SYS-ITEMS`, `SYS-REALTIME` | `done` | L1169 `Phase 2 planters lifecycle...`; L1259 `Phase 2 nectars decay, offline progress...`; L2402 `...Offline Summary...`; L2939 `D2 planters grant field pollen bonus, support reclaiming, and drop bitterberry on color match` |
| `SYS-AMULETS-1` | `core` | `src/game/systems/amulets.ts` (часть 1/2, L1–462: тиры и крафт/реролл Star, Moon, King Beetle, Stick Bug, Cog, Ant амулетов) | `CAT-RUST`, `SYS-BEES-1`, `SYS-ITEMS` | `done` | L2017 `...Cog Amulet...`; L2286 `...Ant Challenge, Ant Amulet...` |
| `SYS-AMULETS-2` | `core` | `src/game/systems/amulets.ts` (часть 2/2, L463–682: `getAmuletBonuses`, форматирование, `rollBossAmuletDrop`, `resolveBossAmuletDrop`) | `SYS-AMULETS-1` | `done` | L2896 `D1 boss amulet drop generates King Beetle & Shell amulets with armor and equip/keep choices` |
| `SYS-ROBO-1` | `core` | `src/game/systems/roboChallenge.ts` (часть 1/2, L1–524: драйвы, Robo Pass, старт рана, учёт пыльцы/мобов, завершение раунда) | `CAT-RUST`, `SYS-BEES-1`, `SYS-ITEMS` | `done` | L1946 `Phase 6 catalogs, Drive boosts...`; L2017 `Phase 6 Robo Challenge loop...` |
| `SYS-ROBO-2` | `core` | `src/game/systems/roboChallenge.ts` (часть 2/2, L525–865: переход на след. раунд, покупка/скип/реролл апгрейдов, финиш рана, покупка драйвов, Digital Bee) | `SYS-ROBO-1` | `done` | L2017 `Phase 6 Robo Challenge loop, upgrades, Cog Amulet, and Digital Bee progression` |
| `SYS-ECONOMY-1` | `core` | `src/game/systems/economy.ts` (часть 1/3, L598–1039 + L1282–1329, ~490 строк: покупка/экипировка рюкзаков, инструментов, спринклеров, масок, ботинок, поясов, гвардов; `isPointInToolZone`, `getGatherCoefficient`, `computeToolSwingPower`, `addDirectHoney`, `convertPollenAmount`) | `CAT-RUST`, `SYS-BEES-1`, `SYS-ITEMS` | `done` | L351 `buying and equipping backpacks...`; L375 `tools buy, equip, scale gather coefficient, and match directional shapes`; L681 `sprinklers buy, equip...`; L822 `Phase 5 masks, boots, and belts apply bonuses...`; L2672 `Custom per-tool farming patterns...` |
| `SYS-WIND-SHRINE` | `core` | `src/game/systems/windShrine.ts` (L1–448) | `CAT-RUST`, `SYS-BEES-1`, `SYS-ECONOMY-1`, `SYS-ITEMS`, `SYS-REALTIME`, `SYS-STICKERS` | `done` | — (дополнительно покрывается интеграцией в `getPollenMultiplierBreakdown` и санитизацией в `SYS-SAVE-2`) |
| `SYS-ECONOMY-2` | `core` | `src/game/systems/economy.ts` (часть 2/3, L106–597, ~492 строки: сеты экипировки, защита/HP, скорость, `getPollenMultiplierBreakdown`, `getColorPollenBuffMultiplier`, `getSwarmAttackMultiplier`, `getCritStats`) | `SYS-ECONOMY-1`, `SYS-AMULETS-2`, `SYS-BADGES`, `SYS-BEEQUIPS-2`, `SYS-BUFFS`, `SYS-PLANTERS`, `SYS-ROBO-1`, `SYS-STICKERS`, `SYS-WIND-SHRINE`, `SYS-WORLD` | `done` | L523 `all 9 stacking buff tokens and crit stats compute cleanly`; L699 (множители); L1259 `...economy buff multipliers`; L1859 (сеты экипировки); L3101 `K1-K4 unified pollen multiplier breakdown enforces category caps, soft cap, field boost locality, and monotonicity` |
| `SYS-ECONOMY-3` | `core` | `src/game/systems/economy.ts` (часть 3/3, L1040–1281 + L1330–1383, ~296 строк: `getConvertRatePerSec`, `getInstantConversionRatio`, `getPlayerStatSummary`, `getConversionMultiplier`, `addPollen`, `addColoredPollenBatch`, `getTabBadgeCounts`) | `SYS-ECONOMY-2`, `SYS-META`, `SYS-CRAFTING` | `done` | L315 `backpack capacity starts at 200...`; L339 `colored pollen batch...`; L391 `hive conversion rate...`; L822 (stat summary); L2770 `getBackpackCapacity, isBackpackFull, addPollen, and addColoredPollenBatch agree with active capacity buffs`; L3229 `L2/L3 economy & progression invariants...` |
| `SYS-COMBAT` | `core` | `src/game/systems/combat.ts` (L1–188) | `CAT-RUST`, `SYS-ECONOMY-1`, `SYS-ITEMS`, `SYS-WORLD` | `done` | L1114 `Phase 1 combat helpers scale HP, phase 2 strikes, rogue field selection, drops...`; L2828 `C3 mob/boss attackStyle coverage and computeLeadAimTarget velocity prediction`; L2846 `C4 mob and boss level scales monotonically with progress power` |
| `SYS-EVENTS-1` | `core` | `src/game/systems/events.ts` (часть 1/2, L1–370: Sprouts, Honey Storm, Stick Bug) | `CAT-RUST`, `SYS-ECONOMY-1`, `SYS-ITEMS`, `SYS-REALTIME` | `done` | L1447 `Phase 3 special shop, Sprouts, Honey Storm, Stick Bug...` |
| `SYS-EVENTS-2` | `core` | `src/game/systems/events.ts` (часть 2/2, L371–640: Meteor Shower, Gumdrop Rain, расписание мировых событий) | `SYS-EVENTS-1` | `done` | L2208 `Phase 7 world event scheduler, Meteor Shower, and Gumdrop Rain` |
| `SYS-MINIGAMES` | `core` | `src/game/systems/minigames.ts` (L1–359) | `CAT-RUST`, `SYS-ECONOMY-1`, `SYS-ITEMS`, `SYS-REALTIME` | `done` | L2286 `Phase 7 Memory Match minigame (3 tiers), Ant Challenge...` |
| `SYS-SAVE-1` | `core` | `src/game/systems/save.ts` (часть 1/2, L1–545: `SAVE_VERSION = 10`, ключи, `createInitialSaveState`, `serializeSaveState`, санитайзеры подсистем до `sanitizeKillCounts`) | `CAT-RUST`, `SYS-ECONOMY-1`, `SYS-ITEMS`, `SYS-REALTIME`, `SYS-ROBO-1`, `SYS-STICKERS`, `SYS-WIND-SHRINE` | `done` | L2756 `clickToMove defaults to false and survives save serialization/deserialization` |
| `SYS-SAVE-2` | `core` | `src/game/systems/save.ts` (часть 2/2, L546–1103: `sanitizeRoboRunState`..`sanitizeWindShrine`, `deserializeSaveState` с миграциями v3..v10, `importSaveStateFromText`) | `SYS-SAVE-1`, `SYS-ECONOMY-3` | `done` | L744 `save v4 roundtrips cleanly and migrates legacy v3...`; L822 (v4 persist); L1017 `Phase 0 v4->v5 migration and malformed save sanitization...`; L1114 (save sanitization); L1447 (v5 mutation persistence); L1666 (v5 badge persistence); L1742 (v6 persistence); L1946 (v6->v7); L2286 (v8->v9); L2402 (Save Import); L2700 (`tunnel_bear->tunnel_golem` migration) |
| `CORE-LOGIC-FACADE` | `core` | `src/game/logic.ts` + интеграционный прогон `scripts/sim.ts` | Все `SYS-*` | `done` | L3229 `L2/L3 economy & progression invariants... calibrated simulation targets` (`runEconomySimulation`) |

---

## Этап 3. Детерминированная симуляция мира (`src/game/engine/*` → `core`)

> Из `src/game/engine/*` и `src/game/engine.ts` в `core` переносится только чистая логика симуляции (спавн и реген цветов по `hash2D`, движение/ИИ пчёл, мобов и боссов, токены, спринклеры, мировые события, тик симуляции), без Canvas2D, `AudioContext` и DOM.

| ID | Крейт | Файл TS (диапазон строк) | Зависимости | Статус | Привязанные тесты (`src/game/logic.test.ts`) |
|---|---|---|---|---|---|
| `SIM-CTX` | `core` | `src/game/engine/EngineContext.ts` (L1–123, интерфейсы/события симуляции без визуальных эффектов) | `CORE-LOGIC-FACADE` | `done` | — |
| `SIM-SPRINKLER` | `core` | `src/game/engine/SprinklerController.ts` (L1–168) | `SIM-CTX` | `done` | — |
| `SIM-TOKEN` | `core` | `src/game/engine/TokenController.ts` (L1–597) | `SIM-CTX` | `done` | — |
| `SIM-SWARM-1` | `core` | `src/game/engine/BeeSwarmController.ts` (часть 1/2, L1–520: синхронизация роя, движение/сбор пыльцы, конвертация у улья) | `SIM-CTX` | `done` | — |
| `SIM-SWARM-2` | `core` | `src/game/engine/BeeSwarmController.ts` (часть 2/2, L521–1038: бой пчёл, абилки и спавн токенов) | `SIM-SWARM-1`, `SIM-TOKEN` | `done` | — |
| `SIM-MOBS-1` | `core` | `src/game/engine/MobBossController.ts` (часть 1/2, L1–600: спавн/тик полевых мобов, Robo-мобы) | `SIM-CTX` | `done` | — |
| `SIM-MOBS-2` | `core` | `src/game/engine/MobBossController.ts` (часть 2/2, L601–1203: боссы, фазы, уклонение/снаряды, амулеты) | `SIM-MOBS-1` | `done` | — |
| `SIM-EVENTS-1` | `core` | `src/game/engine/WorldEventController.ts` (часть 1/3, L1–550: Sprouts, Honey Storm) | `SIM-CTX`, `SIM-TOKEN` | `done` | — |
| `SIM-EVENTS-2` | `core` | `src/game/engine/WorldEventController.ts` (часть 2/3, L551–1100: Stick Bug, Meteor Shower, Gumdrop Rain) | `SIM-EVENTS-1` | `done` | — |
| `SIM-EVENTS-3` | `core` | `src/game/engine/WorldEventController.ts` (часть 3/3, L1101–1651: Firefly/Night, Robo/Ant челлендж-ран в мире) | `SIM-EVENTS-2`, `SIM-MOBS-2` | `done` | — |
| `SIM-ENGINE-1` | `core` | `src/game/engine.ts` (часть 1/6, L1–560: состояние мира симуляции, инициализация, поля/цветы, чанки) | `CORE-RANDOM`, `SIM-SPRINKLER`, `SIM-SWARM-2`, `SIM-MOBS-2`, `SIM-EVENTS-3` | `done` | — |
| `SIM-ENGINE-2` | `core` | `src/game/engine.ts` (часть 2/6, L561–1120: движение игрока, коллизии, ворота полей, улей/блендер/шрайн триггеры) | `SIM-ENGINE-1` | `done` | — |
| `SIM-ENGINE-3` | `core` | `src/game/engine.ts` (часть 3/6, L1121–1680: взмах инструментом, сбор пыльцы по формам зон, криты) | `SIM-ENGINE-2` | `done` | — |
| `SIM-ENGINE-4` | `core` | `src/game/engine.ts` (часть 4/6, L1681–2240: тик роя/конвертации/баффов/плантаторов, оффлайн-синк) | `SIM-ENGINE-3` | `done` | — |
| `SIM-ENGINE-5` | `core` | `src/game/engine.ts` (часть 5/6, L2241–2800: боевой цикл, публичные команды от UI к симуляции) | `SIM-ENGINE-4` | `done` | — |
| `SIM-ENGINE-6` | `core` | `src/game/engine.ts` (часть 6/6, L2801–3347: снапшот HUD, события визуала/аудио для крейта `game`) | `SIM-ENGINE-5` | `done` | — |

---

## Этап 4. Презентация, аудио и 3D-рендер на Bevy (`game`, позже)

> Этот этап подключает крейт `game` в `Cargo.toml` и переносит/адаптирует Canvas2D/WebAudio-слои под Bevy 3D.

| ID | Крейт | Файл TS (диапазон строк) | Зависимости | Статус | Привязанные тесты (`src/game/logic.test.ts`) |
|---|---|---|---|---|---|
| `GAME-SCAFFOLD` | `game` | Создание `game/Cargo.toml`, `game/src/main.rs` (подключение `bevy` и `roymed_core`) | `SIM-ENGINE-6` | `done` | — |
| `GAME-THEME` | `game` | `src/game/theme.ts` (L1–323) | `GAME-SCAFFOLD` | `done` | — |
| `GAME-AUDIO` | `game` | `src/game/audio.ts` (L1–320, адаптация процедурного звука под Bevy Audio) | `GAME-SCAFFOLD` | `done` | — |
| `GAME-RENDER-TYPES` | `game` | `src/game/render/types.ts` (L1–436, ECS-компоненты визуальных сущностей) | `GAME-THEME`, `SIM-ENGINE-6` | `done` | — |
| `GAME-RENDER-FLOWERS-1` | `game` | `src/game/render/flowers.ts` (часть 1/2, L1–506) | `GAME-RENDER-TYPES` | `done` | — |
| `GAME-RENDER-FLOWERS-2` | `game` | `src/game/render/flowers.ts` (часть 2/2, L507–1012) | `GAME-RENDER-FLOWERS-1` | `done` | — |
| `GAME-RENDER-EFFECTS-1` | `game` | `src/game/render/effects.ts` (часть 1/3, L1–500) | `GAME-RENDER-TYPES` | `done` | — |
| `GAME-RENDER-EFFECTS-2` | `game` | `src/game/render/effects.ts` (часть 2/3, L501–1000) | `GAME-RENDER-EFFECTS-1` | `done` | — |
| `GAME-RENDER-EFFECTS-3` | `game` | `src/game/render/effects.ts` (часть 3/3, L1001–1490) | `GAME-RENDER-EFFECTS-2` | `done` | — |
| `GAME-RENDER-CHARS-1` | `game` | `src/game/render/characters.ts` (часть 1/5, L1–510) | `GAME-RENDER-TYPES` | `done` | — |
| `GAME-RENDER-CHARS-2` | `game` | `src/game/render/characters.ts` (часть 2/5, L511–1020) | `GAME-RENDER-CHARS-1` | `done` | — |
| `GAME-RENDER-CHARS-3` | `game` | `src/game/render/characters.ts` (часть 3/5, L1021–1530) | `GAME-RENDER-CHARS-2` | `done` | — |
| `GAME-RENDER-CHARS-4` | `game` | `src/game/render/characters.ts` (часть 4/5, L1531–2040) | `GAME-RENDER-CHARS-3` | `done` | — |
| `GAME-RENDER-CHARS-5` | `game` | `src/game/render/characters.ts` (часть 5/5, L2041–2542) | `GAME-RENDER-CHARS-4` | `done` | — |
| `GAME-RENDER-WORLD-1` | `game` | `src/game/render/world.ts` (часть 1/5, L1–570, `ROAD_SEGMENTS` и базовая геометрия карты) | `GAME-RENDER-TYPES` | `done` | L3039 `E1 expanded world keeps HIVE_PLAZA centered, unstretched road widths, and valid field/boss/road bounds` |
| `GAME-RENDER-WORLD-2` | `game` | `src/game/render/world.ts` (часть 2/5, L571–1140) | `GAME-RENDER-WORLD-1` | `done` | — |
| `GAME-RENDER-WORLD-3` | `game` | `src/game/render/world.ts` (часть 3/5, L1141–1710) | `GAME-RENDER-WORLD-2` | `done` | — |
| `GAME-RENDER-WORLD-4` | `game` | `src/game/render/world.ts` (часть 4/5, L1711–2280) | `GAME-RENDER-WORLD-3` | `done` | — |
| `GAME-RENDER-WORLD-5` | `game` | `src/game/render/world.ts` (часть 5/5, L2281–2835) | `GAME-RENDER-WORLD-4` | `done` | — |
| `GAME-UI-1` | `game` | Chunky UI примитивы, палитра `--ui-*`, ASCII-транслитерация, локальное сохранение и HUD/Title/Pause/EntityInspect (`game/src/ui/{common,mod,hud,screens}.rs`) | `GAME-SCAFFOLD`, `GAME-RENDER-CHARS-5` | `done` | — *(не проверено cargo)* |
| `GAME-UI-2` | `game` | Дроуэр Рой/Улей/Яйца/Инспектор пчёл/Разбор множителей (`game/src/ui/swarm.rs`) | `GAME-UI-1` | `done` | — *(не проверено cargo)* |
| `GAME-UI-3` | `game` | Магазин (8 подвкладок), Инвентарь/Хотбар, Горная карта/События, Ранги/Значки (`game/src/ui/{shop,inventory_map_ranks}.rs`) | `GAME-UI-1` | `done` | — *(не проверено cargo)* |
| `GAME-UI-4` | `game` | Модальные окна (`EggHatch`, `Blender`, `WindShrine`, `AmuletDrop`, `MemoryMatch`) + интеграция `GameUiPlugin`, хотбар `1..=10` и `SimEvent` в `game/src/{lib,app}.rs` | `GAME-UI-2`, `GAME-UI-3` | `done` | — *(не проверено cargo)* |

---

## Покрытие тестов из `src/game/logic.test.ts` (57/57)

Все 57 тестов привязаны к задачам:
- L315 → `SYS-ECONOMY-3`
- L339 → `SYS-ECONOMY-3`
- L351 → `SYS-ECONOMY-1`
- L375 → `SYS-ECONOMY-1`
- L391 → `SYS-ECONOMY-3`
- L415 → `CAT-RUST`, `SYS-BEES-1`
- L447 → `SYS-BEES-1`
- L492 → `SYS-BEES-2`
- L523 → `SYS-BUFFS`, `SYS-ECONOMY-2`
- L544 → `CAT-RUST`, `SYS-WORLD`
- L630 → `SYS-WORLD`
- L663 → `SYS-WORLD`, `SYS-BEES-2`
- L681 → `SYS-ECONOMY-1`
- L699 → `SYS-ITEMS`, `SYS-ECONOMY-2`
- L744 → `SYS-SAVE-2`
- L822 → `SYS-ECONOMY-1`, `SYS-ECONOMY-3`, `SYS-SAVE-2`
- L903 → `SYS-BEES-1`
- L982 → `SYS-REALTIME`, `SYS-ITEMS`
- L1017 → `SYS-SAVE-2`
- L1085 → `CAT-RUST`
- L1114 → `SYS-COMBAT`, `SYS-SAVE-2`
- L1158 → `CAT-RUST`
- L1169 → `SYS-PLANTERS`
- L1259 → `SYS-PLANTERS`, `SYS-ECONOMY-2`
- L1310 → `SYS-CRAFTING`, `SYS-ITEMS`
- L1377 → `SYS-BEES-2`
- L1447 → `SYS-ITEMS`, `SYS-EVENTS-1`, `SYS-SAVE-2`
- L1551 → `SYS-BEEQUIPS-1`, `SYS-BEEQUIPS-2`
- L1666 → `SYS-BADGES`, `SYS-SAVE-2`
- L1742 → `SYS-CRAFTING`, `SYS-ITEMS`, `SYS-SAVE-2`
- L1859 → `CAT-RUST`, `SYS-BEEQUIPS-2`, `SYS-ECONOMY-2`
- L1946 → `CAT-RUST`, `SYS-ROBO-1`, `SYS-SAVE-2`
- L2017 → `SYS-ROBO-1`, `SYS-ROBO-2`, `SYS-AMULETS-1`
- L2167 → `SYS-STICKERS`
- L2208 → `SYS-EVENTS-2`
- L2286 → `SYS-MINIGAMES`, `SYS-AMULETS-1`, `SYS-SAVE-2`
- L2402 → `SYS-META`, `SYS-PLANTERS`, `SYS-SAVE-2`
- L2545 → `SYS-BEES-2`
- L2628 → `SYS-WORLD`
- L2672 → `SYS-ECONOMY-1`
- L2700 → `CAT-RUST`, `SYS-BEES-1`, `SYS-SAVE-2`
- L2756 → `SYS-SAVE-1`, `SYS-SAVE-2`
- L2770 → `SYS-ECONOMY-3`
- L2797 → `CORE-RANDOM`
- L2816 → `CAT-RUST`
- L2822 → `CAT-RUST`
- L2828 → `CAT-RUST`, `SYS-COMBAT`
- L2846 → `SYS-COMBAT`
- L2896 → `SYS-AMULETS-2`
- L2939 → `SYS-PLANTERS`
- L2987 → `CAT-RUST`, `SYS-CRAFTING`
- L3015 → `SYS-STICKERS`
- L3039 → `CAT-RUST`, `GAME-RENDER-WORLD-1`
- L3073 → `CAT-RUST`
- L3101 → `SYS-ECONOMY-2`
- L3172 → `SYS-BUFFS`
- L3229 → `CAT-RUST`, `SYS-ECONOMY-3`, `CORE-LOGIC-FACADE`
