mod game;

use std::sync::{LazyLock, Mutex};

use crate::game::{Game, GameLoopIterationResult};

static GAME_MEMORY: LazyLock<Mutex<Box<Game>>> =
    LazyLock::new(|| Mutex::new(Box::new(Game::new())));

pub fn run_game() {
    let mut game = GAME_MEMORY.lock().expect("can retrieve");
    let game = game.as_mut();

    loop {
        if matches!(
            game.do_one_game_loop_iteration(),
            GameLoopIterationResult::ExitGame
        ) {
            return;
        }
    }
}
