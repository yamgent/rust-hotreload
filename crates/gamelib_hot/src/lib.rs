use gamelib::{Game, GameLoopIterationResult};

/// Contains information about the game memory, and pointer
/// to the actual game memory itself
#[repr(C)]
pub struct GameMemory {
    /// The size of `game_memory`
    pub game_memory_size: usize,

    /// All game memory that the game used, that hopefully
    /// can be transplanted to a future newer game instance
    pub game_memory: *mut Game,
}

/// # Returns
/// A struct of `GameMemory`
///
/// # Safety
/// Nil. You may want to drop GameMemory to fulfill RAII, but Rust
/// does not guarantee Drop anyway
#[unsafe(no_mangle)]
pub extern "C" fn devhot_init() -> GameMemory {
    let game = Box::leak(Box::new(Game::new()));

    GameMemory {
        game_memory_size: size_of::<Game>(),
        game_memory: game as *mut Game,
    }
}

/// # Returns
/// - `true` if game should continue.
/// - `false` if game should exit.
///
/// # Safety
/// `game` must be the value either obtained from current `devhot_init()`,
/// or if reusing the previous game instance's memory, that we have verified
/// that the previous game instance's memory is acceptable through our current
/// `devhot_can_accept_previous_memory()`
#[unsafe(no_mangle)]
pub extern "C" fn devhot_run_game(game: *mut Game) -> bool {
    // SAFETY: Caller satisfies our guarantee mentioned in the Safety section
    let game: &mut Game = unsafe { &mut *game };

    !matches!(
        game.do_one_game_loop_iteration(),
        GameLoopIterationResult::ExitGame
    )
}

/// # Returns
/// Whether we can re-use the previous game instance's memory. If yes, you
/// are allowed to hot-reload. Otherwise, the game must fully restart with
/// new memory obtained from `devhot_init()`.
///
/// # Safety
/// - `previous_game_memory_size` must come from previous game instance's `devhot_init()`
#[unsafe(no_mangle)]
pub extern "C" fn devhot_can_accept_previous_memory(previous_game_memory_size: usize) -> bool {
    // verify struct type is "equivalent"
    // NOTE: quite hard to do in reality, we assume that as long as the size is the same,
    // then it should be equivalent
    previous_game_memory_size == size_of::<Game>()
}
