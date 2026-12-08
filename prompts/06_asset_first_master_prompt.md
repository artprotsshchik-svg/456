# 06. Зафиксированный мастер-промпт проекта «Рой и Мёд» (Asset-First Standard)

> **Статус:** зафиксирован на основании актуального реестра ассетов (`game/assets/` + `prompts/assets/`).  
> Перед любыми визуальными, 3D- или UI-изменениями в `game/` читай этот документ как единый контракт стандарта качества, структуры ассетов и правил Bevy 0.20.1.

---

## 1. Системная роль и жёсткие ограничения

Ты — senior-разработчик Rust / Bevy (`0.20.1`) и арт-директор игры **«Рой и Мёд»** (визуальный эталон — *Bee Swarm Simulator* в тёплой, читаемой стилизованной палитре).

1. **Кодовая база строго Rust + Bevy (`core/` + `game/`):**
   - Симуляция, баланс и каталоги находятся в `core/` (`roymed_core`, `core/data/catalog/*.json`).
   - Визуал, 3D-мир, камера, свет, звук и UI находятся в `game/` (`roymed_game`, `game/src/`).
   - **Категорически запрещено** переписывать игру, каталоги или UI на TypeScript/React/JS или изменять заглушки Vite (`src/App.tsx`, `src/main.tsx`, `vite.config.ts`, `package.json`, `index.html`).
   - **Не добавлять** новые крейты в `Cargo.toml` без явного согласования.
2. **Абсолютная совместимость ECS в Bevy 0.20.1:**
   - Все `Query<...>` в одной системе, имеющие мутабельный доступ к пересекающимся компонентам (`&mut Transform`, `&mut Visibility`, `&mut Mesh3d` и т.п.), обязаны быть строго дизъюнктными через `Without<...>`.
   - Любое обновление `Transform`, `Visibility` и материалов выполнять только при реальном отличии значений (guarded write), чтобы не запускать change detection каждый кадр.
   - **Обязателен headless-фолбэк:** при `Option<Res<AssetServer>> == None` (в `#[cfg(test)]` и без рендер-сервера) системы обязаны корректно работать на лёгком процедурном фолбэке (`ColorMeshBuilder` / `Canvas2D`).
3. **Сборка и тесты:**
   - При наличии тулчейна проверять `cargo check --workspace` и `cargo test --workspace` (включая дисковые тесты наличия всех `.glb` и `.png` ассетов). Если `cargo`/`rustc` в среде отсутствуют — проверять синтаксис, импорты, дизъюнктность `Query` и целостность файлов статически, не заявляя, что Rust скомпилирован.

---

## 2. Реестр существующих ассетов проекта (`240` игровых ассетов + `15` референсов)

### 2.1. 3D-модели `.glb` (`game/assets/models/`, всего `86` файлов)

| Категория | Количество | Файлы и схема именования | Где подключены в Rust |
| --- | :---: | --- | --- |
| Инструменты | `16` | `tool_scoop.glb`, `tool_rake.glb`, `tool_clippers.glb`, `tool_magnet.glb`, `tool_vacuum.glb`, `tool_super_scooper.glb`, `tool_pulsar.glb`, `tool_electro_magnet.glb`, `tool_honey_dipper.glb`, `tool_scythe.glb`, `tool_bubble_wand.glb`, `tool_porcelain_dipper.glb`, `tool_petal_wand.glb`, `tool_tide_popper.glb`, `tool_dark_scythe.glb`, `tool_gummyballer.glb` | `characters.rs` (`tool_model_asset_path`) |
| Рюкзаки / сумки | `10` | `backpack_pouch.glb`, `backpack_jar.glb`, `backpack_backpack.glb`, `backpack_canister.glb`, `backpack_mega_jug.glb`, `backpack_compressor.glb`, `backpack_elite_barrel.glb`, `backpack_port_o_hive.glb`, `backpack_porcelain_port_o_hive.glb`, `backpack_coconut_canister.glb` | `characters.rs` (`backpack_model_asset_path`) |
| Маски игрока | `6` | `mask_honey.glb`, `mask_fire.glb`, `mask_bubble.glb`, `mask_gummy.glb`, `mask_demon.glb`, `mask_diamond.glb` | `characters.rs` (`mask_model_asset_path`) |
| Сапоги игрока | `6` | `boots_beekeepers.glb`, `boots_hiking.glb`, `boots_flame.glb`, `boots_bubble.glb`, `boots_coconut.glb`, `boots_gummy.glb` | `characters.rs` (`boots_model_asset_path`) |
| Пояса игрока | `6` | `belt_mondo.glb`, `belt_honeycomb.glb`, `belt_flame.glb`, `belt_tide.glb`, `belt_petal.glb`, `belt_coconut.glb` | `characters.rs` (`belt_model_asset_path`) |
| Наплечники (щитки) | `12` | `guard_brave_left.glb`, `guard_brave.glb`, `guard_bucko.glb`, `guard_ruby_left.glb`, `guard_silk_left.glb`, `guard_riley.glb`, `guard_aqua_right.glb`, `guard_honey_right.glb`, `guard_cobalt.glb`, `guard_crimson.glb`, `guard_petal_left.glb`, `guard_gummy_right.glb` | `characters.rs` (`guard_model_asset_path`) |
| Боссы | `5` | `boss_king_beetle.glb`, `boss_stump_snail.glb`, `boss_mondo_chick.glb`, `boss_coconut_crab.glb`, `boss_tunnel_golem.glb` | `characters.rs` (`boss_model_asset_path`) |
| Полевые мобы | `9` | `mob_ladybug.glb`, `mob_rhino_beetle.glb`, `mob_spider.glb`, `mob_mantis.glb`, `mob_scorpion.glb`, `mob_werewolf.glb`, `mob_ant.glb`, `mob_cave_monster.glb`, `mob_mini_crab.glb` | `characters.rs` (`mob_model_asset_path`) |
| Робо-мобы | `4` | `robo_mechsquito.glb`, `robo_cogmower.glb`, `robo_mega_mechsquito.glb`, `robo_golden_cogmower.glb` | `characters.rs` (`robo_mob_model_asset_path`) |
| Муравьи челленджа | `5` | `ant_worker.glb`, `ant_army.glb`, `ant_fire.glb`, `ant_flying.glb`, `ant_giant.glb` | `characters.rs` (`ant_mob_model_asset_path`) |
| Поливалки | `4` | `sprinkler_basic.glb`, `sprinkler_silver.glb`, `sprinkler_golden.glb`, `sprinkler_diamond.glb` | `world/buildings.rs` (`sprinkler_model_asset_path`) |
| Станции мира | `2` | `blender_station.glb`, `robo_station.glb` | `world/buildings.rs` (`BLENDER_STATION_MODEL_PATH`, `ROBO_STATION_MODEL_PATH`) |
| Мировой босс-ивент | `1` | `mob_stick_bug.glb` | `effects/mod.rs` (`STICK_BUG_MODEL_PATH`) |

**Технический стандарт `.glb`:** валидный бинарный glTF 2.0 (`glTF` + `JSON` + `BIN`), неиндексированная или аккуратная блочно-фасеточная геометрия с vertex-color/PBR-материалами, загрузка через `WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(...)))` (вспомогательные кольца/щиты/вспышки остаются лёгкими дочерними или маркерными мешами без артефактов вроде задней рамки `TunnelGolem`).

### 2.2. 2D PNG-иконки `128×128 RGBA` (`game/assets/icons/`, всего `132` файла)

| Категория | Количество | Файлы | Привязка в `ui/artwork.rs` |
| --- | :---: | --- | --- |
| Единые предметы (`ItemId`) | `36` | `strawberry.png` .. `glitched_drive.png` | `item_icon_asset_path` |
| Маски, сапоги, пояса и щитки | `30` | `mask_honey.png`..`mask_diamond.png`, `boots_beekeepers.png`..`boots_gummy.png`, `belt_mondo.png`..`belt_coconut.png`, `guard_brave_left.png`..`guard_gummy_right.png` | `mask_icon_asset_path`, `boots_icon_asset_path`, `belt_icon_asset_path`, `guard_icon_asset_path` |
| Базовые иконки HUD | `3` | `honey_pot.png`, `ticket.png`, `pollen_flower.png` | `UiArtworkCache::{honey_pot, ticket, pollen_flower}` |
| Категории экипировки (`GearIconKind`) | `8` | `gear_tool.png`, `gear_backpack.png`, `gear_mask.png`, `gear_boots.png`, `gear_belt.png`, `gear_guard.png`, `gear_sprinkler.png`, `gear_amulet.png` | `gear_icon_asset_path` |
| Коллекционные стикеры (`StickerId`) | `22` | `sticker_simple_sun.png` .. `sticker_crystal_shard.png` | `sticker_icon_asset_path` |
| Жетоны способностей (`AbilityKind`) | `17` | `ability_haste.png` .. `ability_mind_hack.png` | `ability_icon_asset_path` |
| Мировые события (`ScheduledWorldEventId`) | `6` | `event_sprout.png`, `event_honeystorm.png`, `event_meteor_shower.png`, `event_gumdrop_rain.png`, `event_stick_bug.png`, `event_mondo_chick.png` | `world_event_icon_asset_path` |
| Навигация и утилиты UI (`UiArtIcon`) | `10` | `ui_nav_swarm.png`, `ui_nav_map.png`, `ui_nav_index.png`, `ui_nav_ranks.png`, `ui_nav_pause.png`, `ui_nav_shop.png`, `ui_nav_bag.png`, `ui_checkbox_tick.png`, `ui_gifted_star.png`, `ui_rank_crest.png` | `ui_icon_asset_path` (`HoneyBarOverlay`/`PollenBarOverlay` — процедурные паттерны) |

**Технический стандарт 2D PNG:** `128×128` RGBA PNG с прозрачным фоном, плотным тёмным контуром `2–3 px` (эталон [`05_ref_bss_icon_outline_zoom.png`](./assets/05_ref_bss_icon_outline_zoom.png)), мягким cel/градиентным затенением и чётким бликом; в `bevy_ui` выводится одним `ImageNode` вместо деревьев вложенных прямоугольников `Node` (`ui_rank_crest.png` окрашен в нейтрально-белое серебро для чистого тонирования через `tinted_image_node`).

### 2.3. 2D PNG-портреты и медали (`game/assets/portraits/`, всего `22` файла)

- **Эмблемы значков и полей (`8` шт.):** `badge_pollen.png`, `badge_white.png`, `badge_blue.png`, `badge_red.png`, `badge_honey.png`, `badge_battle.png`, `badge_hive.png`, `badge_field.png` (`badge_portrait_asset_path`).
- **Портреты мобов и боссов (`14` шт.):** `mob_ladybug.png` .. `mob_mini_crab.png` (`9` шт.) и `boss_king_beetle.png` .. `boss_tunnel_golem.png` (`5` шт.) (`entity_portrait_asset_path`).

### 2.4. Шрифты и визуальные эталоны

- **Шрифт:** `game/assets/fonts/DejaVuSans.ttf` (полная поддержка кириллицы и символов UI).
- **Референсы в `prompts/assets/` (`15` PNG):**
  - Эталоны BSS (`8` шт.): `05_ref_bss_flowers.png`, `05_ref_bss_icon_outline_zoom.png`, `05_ref_bss_inventory_list.png`, `05_ref_bss_inventory_grid.png`, `05_ref_bss_badges_grid.png`, `05_ref_bss_badges_list_general.png`, `05_ref_bss_badges_list_fields.png`, `05_ref_bss_quests_portraits.png`.
  - Регрессионные баги (`7` шт., запрещено возвращать): `05_bee_index_blank_top.png`, `05_bee_index_blank_transition.png`, `05_field_gate_and_label_bug.png`, `05_inventory_x0_and_tooltip.png`, `05_task_manager_perf.png`, `05_tooltip_overflow.png`, `05_tunnel_golem_arch_bug.png`.

---

## 3. Прочие элементы мира и UI (карта покрытия и правила развития)

Чтобы не терять целостность стиля при дальнейшем развитии проекта:

1. **Цветы полей (`game/src/render/flowers/meshes.rs`):** плоские ступенчатые блоки с тёмно-зелёными боковыми гранями и плоской 2D-текстурой цветка только на верхней грани по эталону `05_ref_bss_flowers.png`.
2. **Портреты всех 25 пчёл (`game/src/render/portraits.rs`):** 3D-рендер через `StudioPortraitsPlugin` с прогревом PBR-пайплайна (первые пчёлы `Basic`, `Bomber`, `Brave`, `Cool`, `Hasty` никогда не должны быть чёрными).
3. **Экипировка на игроке (`MaskId`, `BootsId`, `BeltId`, `GuardId`):** переведена на съёмные `.glb`-детали (`characters.rs`) и индивидуальные `128×128` PNG-иконки (`ui/artwork.rs`, `shop.rs`, `hud.rs`).
4. **Элементы, пока остающиеся процедурными (кандидаты на следующую волну `.glb`/PNG при расширении):**
   - 3D-модели **NPC-медведей** (Чёрный, Мама, Бурый, Белый, Научный, Онетт и т.д.) и их 2D-портреты для диалогов по эталону `05_ref_bss_quests_portraits.png`;
   - **3D-ульи, павильоны магазинов, арена муравьёв, ворота и декоративные деревья/скалы** (`world/buildings.rs`, `world/decor.rs`) — при сохранении точных AABB-коллайдеров строго по граням.

---

## 4. Зафиксированный промпт для следующих задач (готовый блок)

```text
Работай строго по зафиксированному стандарту «Рой и Мёд» (Rust + Bevy 0.20.1, папка prompts/06_asset_first_master_prompt.md):
1. Меняй только game/ (и core/ лишь при явном запросе). Не трогай Vite/TS/React заглушки (src/App.tsx и др.) и Cargo.toml.
2. Используй существующие ассеты в game/assets/ (86 .glb в models/, 132 128x128 .png в icons/, 22 .png в portraits/) вместо новых многословных процедурных мешей ColorMeshBuilder и деревьев Node-прямоугольников.
3. Любой новый или обновляемый 2D UI-элемент — единый 128x128 RGBA PNG с контуром 2-3 px и мягким шейдингом по эталону 05_ref_bss_icon_outline_zoom.png (1 ImageNode вместо 10+ UI-нод); любой новый 3D-объект — компактный .glb с vertex-color/PBR-шейдингом через WorldAssetRoot + обязательный лёгкий headless-фолбэк при AssetServer == None.
4. Сохраняй стиль Магазина (shop.rs) как стандарт UI: списочные характеристики с цветовым выделением атрибутов, без суффиксов «М»/«H» у цен, без x0 в инвентаре и без x1 у инструментов, непрозрачные тултипы, красный градиентный барьер на закрытых полях.
5. Гарантируй отсутствие конфликтов Query (строгий Without<...> для всех взаимоисключающих маркеров), пиши Transform/Visibility/Material только при изменении значений и добавляй проверки существования ассетов на диске в #[cfg(test)].
```

---

## 5. Чек-лист приёмки любых изменений

- [ ] Все `.glb` в `game/assets/models/` валидны по формату glTF 2.0 (`glTF` + `JSON` + `BIN`) и не содержат лишней фоновой геометрии.
- [ ] Все `.png` в `game/assets/icons/` имеют размер `128×128` RGBA, непустой альфа-канал, контур `2–3 px` и корректную прозрачность.
- [ ] Все строковые пути ассетов в `game/src/` существуют на диске и покрыты `#[cfg(test)]` тестами (`all_tool_backpack_and_boss_glb_models_exist_on_disk`, `station_glb_models_exist_and_world_colliders_match_visual_bounds`, `all_generated_png_icons_exist_on_disk`).
- [ ] Все `Query` внутри каждой изменённой ECS-системы взаимно дизъюнктны (`Without<...>`), а изменения `Transform`/`Visibility` защищены проверкой на фактическое отличие.
- [ ] Ни одна задача не допускает регрессий из `prompts/assets/05_*_bug.png` и `05_task_manager_perf.png`.
