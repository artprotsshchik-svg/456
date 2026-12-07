//! Точка входа приложения `roymed_game` (`GAME-SCAFFOLD`).

fn main() {
    if let Err(err) = roymed_game::run() {
        eprintln!("roymed_game startup error: {err}");
        std::process::exit(1);
    }
}
