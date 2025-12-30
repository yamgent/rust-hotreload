# rust-hotreload

An example repo that shows how one can implement hot reloading in Rust.

## Running the game with hot-reloading

Run the following:

```sh
cargo build --lib
cargo run --bin game_hot
cargo watch -x 'build --lib' # or any of your favourite watcher that can automatically rebuild gamelib_hot
```

When ran this way, the hot reloading message will appear:

```
=======================
HOT RELOADING ENABLED
=======================
```

NOTE: Normally, games' game loop do not stall for player input, and will immediately move on
to the next frame. However, our game in this example project is a "fake" game, it stalls and
does not give back control to the system until the player submits a command. Hence, the hot-reload
will appear to be "late", as it will only reload after the player's input is processed, but in
"real" games, the hot-reloading is instant since those games do not stall for player input.

NOTE: Hot-reloading only works if we have _some guarantee_ that there are no Struct changes. Otherwise,
the game should just be completely restarted instead.

There's no 100% guarantee, but if the mem size remains the same, we will assume that no Struct change occured,
and you will see this:

```
*************
GAMELIB MODIFIED - PROCEED TO HOT-RELOAD
PREV GAME MEM SIZE: 16
CURRENT GAME MEM SIZE: 16
RELOAD COMPLETED
*************
```

However, if the sizes mismatch, then there's definitely a Struct change, and you will see this instead:

```
*************
GAMELIB MODIFIED - PROCEED TO HOT-RELOAD
PREV GAME MEM SIZE: 16
[[WARNING]]: Previous game memory is incompatible. Will restart game instead.
CURRENT GAME MEM SIZE: 40
RELOAD COMPLETED
*************
```

## Running the game normally

"normally" = no hot reloading logic, and the .dll is not needed, gamelib
is compiled into the .exe. You should not see any hot-reloading related
message as well.

```sh
cargo run --bin game
```

## Building the game normally

"normally" = no hot reloading logic, and the .dll is not needed, gamelib
is compiled into the .exe.

```sh
cargo build --bin game
```
