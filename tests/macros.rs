use chess_lab::core::{Square, Variant};
use chess_lab::logic::Game;
use chess_lab::parsing::{fen, square};
use chess_lab::variants::{Chess960, StandardChess, ThreeCheckChess};

#[test]
fn square_macro_creates_expected_square() {
    let a1: Square = square!("a1");
    assert_eq!((a1.file, a1.rank), (0, 0));

    let h8 = square!("h8");
    assert_eq!((h8.file, h8.rank), (7, 7));

    let e4 = square!("e4");
    assert_eq!(e4.to_string(), "e4");
}

#[test]
fn fen_macro_accepts_starting_position() {
    let f: &str = fen!("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    assert_eq!(
        f,
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
    );
}

#[test]
fn fen_macro_accepts_common_positions() {
    let _: &str = fen!("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1");
    let _: &str = fen!("rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2");
    let _: &str = fen!("8/8/8/8/8/8/8/4K2k w - - 0 1");
    let _: &str = fen!("r3k2r/pppppppp/8/8/8/8/PPPPPPPP/R3K2R w KQkq - 0 1");
}

#[test]
fn fen_macro_constructs_the_inferred_type() {
    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    let game: Game = fen!("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    assert_eq!(game.fen(), START);

    let standard: StandardChess = fen!("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    assert_eq!(standard.fen(), START);

    let chess960: Chess960 = fen!("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    assert_eq!(chess960.fen(), START);

    let three_check: ThreeCheckChess =
        fen!("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    assert_eq!(three_check.fen(), START);
}
