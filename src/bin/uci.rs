use chess_engine::{
    ai::negamax, engine::Color, engine::GameStruct, engine::Move, engine::Piece, engine::Square,
};
use std::io::{self, BufRead};

enum UciCommand {
    Uci,
    IsReady,
    UciNewGame,
    SetOption { _option: String },
    Position { base: Position, moves: Vec<String> },
    Go,
    Quit,
    None,
}

enum Position {
    Startpos,
    Fen(String),
}

fn main() {
    let mut game = GameStruct::default();
    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };

        match parse_entry(&line) {
            UciCommand::Uci => {
                println!("id name chessengine");
                println!("id author tomghislain");
                println!("uciok");
            }
            UciCommand::IsReady => println!("readyok"),
            UciCommand::UciNewGame => game = GameStruct::default(),
            UciCommand::SetOption { .. } => (),
            UciCommand::Position { base, moves } => {
                game = match base {
                    Position::Startpos => GameStruct::default(),
                    Position::Fen(fen) => GameStruct::from_fen(&fen),
                };
                for mv in moves {
                    game.make_move(parse_move(&game, &mv));
                }
            }
            UciCommand::Go => print_move(negamax::search_root(&mut game, 5)),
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
        "position" => {
            let base = match words.next() {
                Some("startpos") => Position::Startpos,
                Some("fen") => {
                    let fen = words.by_ref().take(6).collect::<Vec<_>>().join(" ");
                    if fen.split_whitespace().count() != 6 {
                        return UciCommand::None;
                    }
                    Position::Fen(fen)
                }
                _ => return UciCommand::None,
            };
            let moves = match words.next() {
                Some("moves") => words.map(str::to_owned).collect(),
                None => Vec::new(),
                _ => return UciCommand::None,
            };
            UciCommand::Position { base, moves }
        }
        "go" => UciCommand::Go,
        "quit" => UciCommand::Quit,
        _ => UciCommand::None,
    }
}

fn print_move(m: Option<Move>) {
    let col_chars = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'];
    let row_chars = ['1', '2', '3', '4', '5', '6', '7', '8'];
    if let Some(mv) = m {
        print!("bestmove ");
        let col_from = mv.from().as_usize() % 8;
        let row_from = mv.from().as_usize() / 8;
        let col_to = mv.to().as_usize() % 8;
        let row_to = mv.to().as_usize() / 8;
        let col_from_char = col_chars[col_from];
        let row_from_char = row_chars[row_from];
        let col_to_char = col_chars[col_to];
        let row_to_char = row_chars[row_to];
        print!(
            "{}{}{}{}",
            col_from_char, row_from_char, col_to_char, row_to_char
        );
        match mv.promotion() {
            Piece::WQ | Piece::BQ => println!("q"),
            Piece::WR | Piece::BR => println!("r"),
            Piece::WB | Piece::BB => println!("b"),
            Piece::WN | Piece::BN => println!("n"),
            Piece::None => println!(),
            _ => unreachable!("Promotion piece is invalid"),
        }
    } else {
        println!("bestmove 0000")
    }
}

fn parse_move(game: &GameStruct, mv_str: &str) -> Move {
    if mv_str.len() != 4 {
        panic!("Illegal move:{mv_str}")
    }

    let color = game.b.side_to_move;
    let from = parse_square(&mv_str[0..2]);
    let to = parse_square(&mv_str[2..4]);
    let promotion = mv_str
        .chars()
        .nth(5)
        .map_or(Piece::None, |p| match (p, color) {
            ('q', Color::White) => Piece::WQ,
            ('q', Color::Black) => Piece::BQ,
            ('r', Color::White) => Piece::WR,
            ('r', Color::Black) => Piece::BR,
            ('b', Color::White) => Piece::WB,
            ('b', Color::Black) => Piece::BB,
            ('n', Color::White) => Piece::WN,
            ('n', Color::Black) => Piece::BN,
            _ => panic!("Illegal promotion piece:{p}"),
        });

    let mut return_mv = Move::default();
    game.b.feed_legal_moves(|mv| {
        if mv.from() == from && mv.to() == to && mv.promotion() == promotion {
            return_mv = mv;
        }
    });
    if return_mv == Move::default() {
        panic!("Illegal move: {mv_str}");
    }
    return_mv
}

fn parse_square(s: &str) -> Square {
    let bytes = s.as_bytes();
    let file = bytes[0] - b'a';
    let rank = bytes[1] - b'1';

    if file >= 8 || rank >= 8 {
        panic!("Illegal square:{s}")
    }

    Square(rank * 8 + file)
}
