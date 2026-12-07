# Запуск «Рой и Мёд» (Rust / Bevy 0.20.1)

1. Установи Rust: https://rustup.rs (актуальный stable).
2. Windows: нужны «Build Tools for Visual Studio» (C++). Linux: `sudo apt install g++ pkg-config libx11-dev libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`.
3. В корне проекта:
   cargo check --workspace      # проверка
   cargo test --workspace       # тесты
   cargo run -p roymed_game --release
4. Первая сборка Bevy долгая (10-20 минут), дальше быстро. Для слабого ноутбука используй `--release`.
5. Если на ноуте с Vega 8 + GTX 1650 выбирается не тот GPU: `set WGPU_BACKEND=vulkan` (или `dx12`).

Шрифт: game/assets/fonts/DejaVuSans.ttf (вшивается через include_bytes!, лицензия свободная).
Файлы Vite/React (package.json, src/*.tsx и т.д.) для игры не нужны.
