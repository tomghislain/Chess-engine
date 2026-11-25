use chess_engine::engine::Board;
use std::io::{self, BufRead};

enum UciCommand {
    Uci,
    IsReady,
    UciNewGame,
    SetOption { _option: String },
    Position { pos: String },
    GoPerft { depth: u8 },
    Quit,
    None,
}

fn main() {
    let mut board = Board::default();
    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };

        match parse_entry(&line) {
            UciCommand::Uci => {
                println!("id name chessengine");
                println!("id author tomghislain");
                println!("uciok");
            }
            UciCommand::IsReady => println!("readyok"),
            UciCommand::UciNewGame => board = Board::default(),
            UciCommand::SetOption { .. } => (),
            UciCommand::Position { pos } => match pos.as_str() {
                "startpos" => board = Board::default(),
                _ => board = Board::from_fen(&pos),
            },
            UciCommand::GoPerft { depth } => println!("Nodes searched: {}", board.perft(depth)),
            UciCommand::Quit => return,
            UciCommand::None => (),
        }
    }
}

fn parse_entry(line: &str) -> UciCommand {
    let mut words = line.split_whitespace();

    let Some(cmd) = words.next() else {
        return UciCommand::None;
    };

    match cmd {
        "uci" => UciCommand::Uci,
        "isready" => UciCommand::IsReady,
        "ucinewgame" => UciCommand::UciNewGame,
        "setoption" => UciCommand::SetOption {
            _option: "".to_string(),
        },
        "position" => match words.next() {
            Some("startpos") => UciCommand::Position {
                pos: "startpos".to_string(),
            },
            Some("fen") => {
                let fen = words.take(6).collect::<Vec<_>>().join(" ");
                UciCommand::Position { pos: fen }
            }
            _ => UciCommand::None,
        },
        "go" => match words.next() {
            Some("perft") => {
                let depth = words
                    .next()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or_default();
                UciCommand::GoPerft { depth }
            }
            _ => UciCommand::None,
        },
        "quit" => UciCommand::Quit,
        _ => UciCommand::None,
    }
}
