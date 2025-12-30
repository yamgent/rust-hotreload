mod game;

use std::sync::{LazyLock, Mutex};

use crate::game::{Game, GameLoopResult};

static GAME_MEMORY: LazyLock<Mutex<Box<Game>>> =
    LazyLock::new(|| Mutex::new(Box::new(Game::new())));

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RunGameResult {
    Done,
}

impl From<GameLoopResult> for RunGameResult {
    fn from(value: GameLoopResult) -> Self {
        match value {
            GameLoopResult::Done => RunGameResult::Done,
        }
    }
}

pub fn run_game() -> RunGameResult {
    let mut game = GAME_MEMORY.lock().expect("can retrieve");
    game.as_mut().game_loop().into()
}
