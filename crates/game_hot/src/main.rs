use std::{
    ffi::c_void,
    fs::{self, Metadata},
    time::{SystemTime, UNIX_EPOCH},
};

use libloading::{Library, Symbol};

const HOT_DLL_PATH: &str = "./target/debug/gamelib_hot.dll";

#[repr(C)]
struct GameMemory {
    game_memory_size: usize,
    game_memory: *mut c_void,
}

struct GameLibData<'lib> {
    lib_metadata: Metadata,
    init: Symbol<'lib, unsafe extern "C" fn() -> GameMemory>,
    run_game: Symbol<'lib, unsafe extern "C" fn(*mut c_void) -> bool>,
    can_accept_previous_memory: Symbol<'lib, unsafe extern "C" fn(usize) -> bool>,
}

fn load_game_lib() -> Library {
    // we cannot just use the dll directly, it will lock up the dll
    // and then the rust compiler will no longer be able to overwrite it

    // make a copy with the timestamp instead
    let hot_dll_copy_path = format!(
        "{}.{}.dll",
        HOT_DLL_PATH,
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("can convert")
            .as_secs()
    );
    fs::copy(HOT_DLL_PATH, &hot_dll_copy_path).expect("can copy");

    // SAFETY: Don't have init or deinit procedure, is our library
    unsafe { Library::new(hot_dll_copy_path).expect("can find dll") }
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
        // SAFETY: `game_memory.game_memory` is obtained from `devhot_init()`
        let game_loop_iteration_result = unsafe { (lib_data.run_game)(game_memory.game_memory) };

        if !game_loop_iteration_result {
            // game requested exit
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
            println!("PREV GAME MEM SIZE: {}", game_memory.game_memory_size);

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

            println!("CURRENT GAME MEM SIZE: {}", game_memory.game_memory_size);
            println!("RELOAD COMPLETED");
            println!("*************");
            println!();
        }
    }
}
