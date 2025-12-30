use gamelib::{Game, GameLoopIterationResult};

#[repr(C)]
pub struct GameMemory {
    game_memory: *mut Game,
    game_memory_size: usize,
}

#[unsafe(no_mangle)]
pub extern "C" fn devhot_init() -> GameMemory {
    let game = Box::new(Game::new());
    let game = Box::leak(game);

    GameMemory {
        game_memory: game as *mut Game,
        game_memory_size: size_of::<Game>(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn devhot_run_game(game: *mut Game) -> bool {
    // SAFETY: Caller guarantee
    let game: &mut Game = unsafe { &mut *game };

    // return false if game wants to exit
    !matches!(
        game.do_one_game_loop_iteration(),
        GameLoopIterationResult::ExitGame
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn devhot_can_accept_previous_memory(previous_game_memory_size: usize) -> bool {
    // verify struct is the "same"

    // NOTE: quite hard to do in reality, we assume that as long as the size is the same,
    // then it should be the same. If not the same, then we cannot hot reload, must restart
    // the game
    previous_game_memory_size == size_of::<Game>()
}
