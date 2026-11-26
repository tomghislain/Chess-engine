use crate::engine::{GameStruct, Move, MoveList};
use std::collections::HashMap;

enum TTFlag {
    Exact,
    UpperBound,
    LowerBound,
}

struct TTEntry {
    hash: u64,
    depth: u8,
    score: isize,
    flag: TTFlag,
}

type TranspositionTable = HashMap<u64, TTEntry>;

fn negamax(
    game: &mut GameStruct,
    depth: u8,
    mut alpha: isize,
    mut beta: isize,
    tt: &mut TranspositionTable,
) -> isize {
    let original_alpha = alpha;
    let original_beta = beta;
    let hash = game.b.hash;

    // Check transposition table
    if let Some(entry) = tt.get(&hash)
        && entry.hash == hash
        && entry.depth >= depth
    {
        match entry.flag {
            TTFlag::Exact => return entry.score,
            TTFlag::LowerBound => alpha = alpha.max(entry.score),
            TTFlag::UpperBound => beta = beta.min(entry.score),
        }
        if alpha >= beta {
            return entry.score;
        }
    }

    if game.is_draw() {
        return 0;
    }

    if depth == 0 {
        return game.b.material_evaluation();
    }

    let mut moves = MoveList::default();
    game.b.get_legal_moves_list(&mut moves);
    if moves.count == 0 {
        if game.b.is_king_checked() {
            return -10000 - depth as isize;
        }
        return 0;
    }

    let mut best_score = isize::MIN;

    for mv in moves.iter() {
        game.make_move(*mv);
        let score = -negamax(game, depth - 1, -beta, -alpha, tt);
        game.unmake_move();

        best_score = best_score.max(score);

        alpha = alpha.max(score);
        if alpha >= beta {
            break;
        }
    }

    let flag = if best_score <= original_alpha {
        TTFlag::UpperBound
    } else if best_score >= original_beta {
        TTFlag::LowerBound
    } else {
        TTFlag::Exact
    };
    tt.insert(
        hash,
        TTEntry {
            hash,
            depth,
            score: best_score,
            flag,
        },
    );

    best_score
}

const INFINITY: isize = 31_415;

pub fn search_root(game: &mut GameStruct, depth: u8) -> Option<Move> {
    let mut tt = TranspositionTable::new();

    let mut alpha = -INFINITY;
    let beta = INFINITY;
    let mut best_score = -INFINITY;
    let mut best_move = None;

    let mut moves = MoveList::default();
    game.b.get_legal_moves_list(&mut moves);
    if moves.count == 0 {
        return None;
    }
    if depth == 0 {
        return moves.get(0);
    }

    for mv in moves.iter() {
        game.make_move(*mv);
        let score = -negamax(game, depth - 1, -beta, -alpha, &mut tt);
        game.unmake_move();

        if score > best_score {
            best_score = score;
            best_move = Some(mv);
        }

        alpha = alpha.max(score);
    }

    best_move.copied()
}
