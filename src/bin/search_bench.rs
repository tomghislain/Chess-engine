use chess_engine::ai::negamax;
use chess_engine::engine::GameStruct;

const BENCH_DEPTH: u8 = 7;

fn main() {
    let start = std::time::Instant::now();
    let mut game =
        GameStruct::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - ");
    let mv_result = negamax::search_root(&mut game, BENCH_DEPTH);
    let mv = mv_result.expect("No move given");
    game.make_move(mv);
    println!("Time taken: {:?}", start.elapsed());
}
