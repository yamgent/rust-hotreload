use gamelib::{Game, GameLoopIterationResult};

fn main() {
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
