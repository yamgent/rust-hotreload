use gamelib::Game;
pub use gamelib::GameLoopIterationResult;

use std::sync::{LazyLock, Mutex};

static GAME_MEMORY: LazyLock<Mutex<Box<Game>>> =
    LazyLock::new(|| Mutex::new(Box::new(Game::new())));

#[unsafe(no_mangle)]
pub extern "C" fn devhot_run_game() -> GameLoopIterationResult {
    let mut game = GAME_MEMORY.lock().expect("can retrieve");
    game.as_mut().do_one_game_loop_iteration()
}
