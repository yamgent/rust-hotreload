use std::{
    ffi::c_void,
    fs::{self, Metadata},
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
    devhot_init: Symbol<'lib, unsafe extern "C" fn() -> GameMemory>,
    devhot_run_game: Symbol<'lib, unsafe extern "C" fn(*mut c_void) -> bool>,
    devhot_can_accept_previous_memory: Symbol<'lib, unsafe extern "C" fn(usize) -> bool>,
}

fn load_game_lib() -> Library {
    if !fs::exists(HOT_DLL_PATH).unwrap_or_default() {
        panic!("run cargo build --lib first");
    }

    // we cannot just use the original dll directly, it will lock up the original dll
    // and then the rust compiler will no longer be able to overwrite the original dll.
    // make a copy dll instead (and make sure to drop() the previous copy.dll first if
    // this is a hot-reload attempt!)
    let hot_dll_copy_path = format!("{}.copy.dll", HOT_DLL_PATH);
    fs::copy(HOT_DLL_PATH, &hot_dll_copy_path).expect("can copy. NOTE: Did you drop(lib) to unlock the previous copy.dll first? Otherwise game_hot process may be locking the copy.dll");

    // SAFETY: Don't have init or deinit procedure, is our library
    unsafe { Library::new(hot_dll_copy_path).expect("can find dll") }
}

fn load_game_lib_data(lib: &'_ Library) -> GameLibData<'_> {
    let lib_metadata = fs::metadata(HOT_DLL_PATH).expect("can find dll metadata");

    // SAFETY: Function type is correct
    let devhot_init = unsafe { lib.get(b"devhot_init").expect("can find function") };
    // SAFETY: Function type is correct
    let devhot_run_game = unsafe { lib.get(b"devhot_run_game").expect("can find function") };
    // SAFETY: Function type is correct
    let devhot_can_accept_previous_memory = unsafe {
        lib.get(b"devhot_can_accept_previous_memory")
            .expect("can find function")
    };

    GameLibData {
        lib_metadata,
        devhot_init,
        devhot_run_game,
        devhot_can_accept_previous_memory,
    }
}

fn main() {
    let mut lib = load_game_lib();
    let mut lib_data = load_game_lib_data(&lib);

    // SAFETY: Nil (see devhot_init() docs)
    let mut game_memory = unsafe { (lib_data.devhot_init)() };

    println!("=======================");
    println!("HOT RELOADING ENABLED");
    println!("=======================");

    loop {
        // SAFETY: `game_memory.game_memory` is obtained from `devhot_init()`,
        // or if it is previous instance's memory, is verified to be safe.
        let game_loop_iteration_result =
            unsafe { (lib_data.devhot_run_game)(game_memory.game_memory) };

        if !game_loop_iteration_result {
            // game requested exit
            return;
        }

        // a better way is to use a watcher, but this will do for our experiment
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

            // NOTE: Must drop the copy library so that the copy library is unlocked
            // and can be replaced. Otherwise load_game_lib() will fail!
            drop(lib);
            lib = load_game_lib();
            lib_data = load_game_lib_data(&lib);

            // SAFETY: `game_memory_size` comes from previous instance's `devhot_init()`
            if !unsafe {
                (lib_data.devhot_can_accept_previous_memory)(game_memory.game_memory_size)
            } {
                println!(
                    "[[WARNING]]: Previous game memory is incompatible. Will restart game instead."
                );
                // SAFETY: Nil (see devhot_init() docs)
                game_memory = unsafe { (lib_data.devhot_init)() };
            }

            println!("CURRENT GAME MEM SIZE: {}", game_memory.game_memory_size);
            println!("RELOAD COMPLETED");
            println!("*************");
            println!();
        }
    }
}
