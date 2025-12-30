mod game;

pub use crate::game::{Game, GameLoopIterationResult};

pub fn run_game() {
    let mut game = Game::new();

    loop {
        if matches!(
            game.do_one_game_loop_iteration(),
            GameLoopIterationResult::ExitGame
        ) {
            return;
        }
    }
}
