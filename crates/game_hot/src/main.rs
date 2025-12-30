use std::fs::{self, Metadata};

use gamelib_hot::{Game, GameLoopIterationResult, GameMemory};
use libloading::{Library, Symbol};

const HOT_DLL_PATH: &str = "./target/debug/gamelib_hot.dll";

struct GameLibData<'lib> {
    lib_metadata: Metadata,
    init: Symbol<'lib, unsafe extern "C" fn() -> GameMemory>,
    run_game: Symbol<'lib, unsafe extern "C" fn(*mut Game) -> u32>,
    can_accept_previous_memory: Symbol<'lib, unsafe extern "C" fn(usize) -> bool>,
}

fn load_game_lib() -> Library {
    // SAFETY: Don't have init or deinit procedure, is our library
    unsafe { Library::new(HOT_DLL_PATH).expect("can find dll") }
}

fn load_game_lib_data(lib: &'_ Library) -> GameLibData<'_> {
    let lib_metadata = fs::metadata(HOT_DLL_PATH).expect("can find dll metadata");

    // SAFETY: Is correct arg type and return type
    let init = unsafe { lib.get(b"devhot_init").expect("can find function") };
    // SAFETY: Is correct arg type and return type
    let run_game = unsafe { lib.get(b"devhot_run_game").expect("can find function") };
    // SAFETY: Is correct arg type and return type
    let can_accept_previous_memory = unsafe {
        lib.get(b"devhot_can_accept_previous_memory")
            .expect("can find function")
    };

    GameLibData {
        lib_metadata,
        init,
        run_game,
        can_accept_previous_memory,
    }
}

fn main() {
    let mut lib = load_game_lib();
    let mut lib_data = load_game_lib_data(&lib);

    // SAFETY: Is our function
    let mut game_memory = unsafe { (lib_data.init)() };

    println!("=======================");
    println!("HOT RELOADING ENABLED");
    println!("=======================");

    loop {
        // SAFETY: Is our function
        let game_loop_iteration_result = unsafe { (lib_data.run_game)(game_memory.game_memory) };

        if game_loop_iteration_result == GameLoopIterationResult::ExitGame as u32 {
            return;
        }

        let current_lib_metadata = fs::metadata(HOT_DLL_PATH).expect("can find dll metadata");

        if current_lib_metadata.modified().expect("can query modified")
            != (lib_data.lib_metadata)
                .modified()
                .expect("can query modified")
        {
            // lib is re-compiled!

            println!();
            println!("*************");
            println!("GAMELIB MODIFIED - PROCEED TO HOT-RELOAD");

            // SAFETY: Don't have init or deinit procedure, is our library
            lib = load_game_lib();
            lib_data = load_game_lib_data(&lib);

            // SAFETY: Is our function
            if !unsafe { (lib_data.can_accept_previous_memory)(game_memory.game_memory_size) } {
                println!(
                    "[[WARNING]]: Previous game memory is incompatible. Will restart game instead."
                );
                // SAFETY: Is our function
                game_memory = unsafe { (lib_data.init)() };
            }

            println!("RELOAD COMPLETED");
            println!("*************");
            println!();
        }
    }
}
