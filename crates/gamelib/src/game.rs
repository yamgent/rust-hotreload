use std::io::Write;

#[derive(Clone, Copy)]
pub struct Game {
    player_position: Room,
    time: i64,
}

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameLoopIterationResult {
    Ok,
    ExitGame,
}

impl Game {
    pub fn new() -> Self {
        Self {
            player_position: Room::Entrance,
            time: 0,
        }
    }

    pub fn do_one_game_loop_iteration(&mut self) -> GameLoopIterationResult {
        print_room_description(self);

        match process_player_command(self) {
            ProcessPlayerCommandResult::ExitGame => GameLoopIterationResult::ExitGame,
            ProcessPlayerCommandResult::Continue => {
                println!("...");
                GameLoopIterationResult::Ok
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Room {
    Entrance,
    RedRoom,
    BlueRoom,
    GreenRoom,
}

fn print_room_description(game: &Game) {
    println!("Time: {}", game.time);
    match game.player_position {
        Room::Entrance => {
            println!(
                "You are at the entrance, you have three rooms beside you. Left, forward and right. Where do you want to go?"
            );
        }
        Room::RedRoom => {
            println!(
                "You are at the red room, but there's nothing interesting here. You can move back to the entrance room."
            );
        }
        Room::GreenRoom => {
            println!("There are a lot of plants here. You can move back to the entrance room");
        }
        Room::BlueRoom => {
            println!("Very BLUE room, but is a dead end. You can move back to the entrance room.");
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ProcessPlayerCommandResult {
    Continue,
    ExitGame,
}

fn process_player_command(game: &mut Game) -> ProcessPlayerCommandResult {
    println!();
    println!("Available commands: quit, wait <int>, move <string>");
    print!("> ");
    std::io::stdout().flush().expect("can flush");

    let mut buffer = String::new();
    std::io::stdin()
        .read_line(&mut buffer)
        .expect("can read line");

    println!();

    let buffer = buffer.trim().to_lowercase();

    if buffer == "quit" {
        println!("Bye bye!");
        return ProcessPlayerCommandResult::ExitGame;
    } else if buffer.starts_with("wait") {
        let time = match buffer.split(" ").nth(1) {
            None => {
                println!("Wait requires a count, you did not supply one.");
                return ProcessPlayerCommandResult::Continue;
            }
            Some(time) => time,
        };

        let time = match time.parse::<i64>() {
            Err(..) => {
                println!("Wait requires a numeric count, you supplied a non-number.");
                return ProcessPlayerCommandResult::Continue;
            }
            Ok(time) => time,
        };

        if time <= 0 {
            println!("You cannot wait for negative / zero time");
            return ProcessPlayerCommandResult::Continue;
        }

        println!("You wait for {} turns...", time);
        game.time += time;
        return ProcessPlayerCommandResult::Continue;
    } else if buffer.starts_with("move") {
        let room = match buffer.split(" ").nth(1) {
            None => {
                println!("Move requires a room name, you did not supply one.");
                return ProcessPlayerCommandResult::Continue;
            }
            Some(room) => room,
        };

        match game.player_position {
            Room::Entrance => match room {
                "left" => {
                    game.player_position = Room::RedRoom;
                    println!("You move to the left room...");
                }
                "forward" => {
                    game.player_position = Room::GreenRoom;
                    println!("You move to the forward room...");
                }
                "right" => {
                    game.player_position = Room::BlueRoom;
                    println!("You move to the right room...");
                }
                _ => {
                    println!("Invalid room {}", room);
                }
            },
            Room::RedRoom | Room::GreenRoom | Room::BlueRoom => {
                if room == "entrance" {
                    game.player_position = Room::Entrance;
                    println!("You move back to entrance room...");
                } else {
                    println!("Invalid room {}", room);
                }
            }
        }
        game.time += 1;
        return ProcessPlayerCommandResult::Continue;
    } else {
        println!("Invalid command '{}'", buffer);
        return ProcessPlayerCommandResult::Continue;
    }
}
