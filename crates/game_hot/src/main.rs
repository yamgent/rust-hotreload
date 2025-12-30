use gamelib_hot::GameLoopIterationResult;
use libloading::Library;

fn main() {
    // SAFETY: Don't have init or deinit procedure, is our library
    let lib = unsafe { Library::new("./target/debug/gamelib_hot.dll").expect("can find dll") };

    // SAFETY: Is correct arg type and return type
    let run_game = unsafe {
        lib.get::<unsafe extern "C" fn() -> u32>(b"devhot_run_game")
            .expect("can find function")
    };

    println!("=======================");
    println!("HOT RELOADING ENABLED");
    println!("=======================");

    loop {
        // SAFETY: Is our function
        let game_loop_iteration_result = unsafe { run_game() };

        if game_loop_iteration_result == GameLoopIterationResult::ExitGame as u32 {
            return;
        }
    }
}
