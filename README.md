# rust-hotreload

An example repo that shows how one can implement hot reloading in Rust.

## Running the game with hot-reloading

Run the following:

```sh
cargo build --lib
cargo run --bin game_hot
cargo watch -x 'build --lib' # or any of your favourite watcher that can automatically rebuild gamelib_hot
```

NOTE: Normally, games' game loop do not stall for player input, and will immediately move on
to the next frame. However, our game in this example project is a "fake" game, it stalls and
does not give back control to the system until the player submits a command. Hence, the hot-reload
will appear to be "late", as it will only reload after the player's input is processed, but in
"real" games, the hot-reloading is instant since those games do not stall for player input.

## Running the game normally

"normally" = no hot reloading logic, and the .dll is not needed, gamelib
is compiled into the .exe.

```sh
cargo run --bin game
```

## Building the game normally

"normally" = no hot reloading logic, and the .dll is not needed, gamelib
is compiled into the .exe.

```sh
cargo build --bin game
```
