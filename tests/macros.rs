use chess_lab::core::{Square, Variant};
use chess_lab::logic::Game;
use chess_lab::parsing::{fen, pgn, square};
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
    assert_eq!(
        three_check.fen(),
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 3+3 0 1"
    );
}

#[test]
fn three_check_fen_accepts_lichess_extension() {
    let game: ThreeCheckChess =
        fen!("rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 3+3 0 3");

    assert_eq!(game.checks, (3, 3));
    assert_eq!(
        game.fen(),
        "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 3+3 0 3"
    );
}

#[test]
fn standard_and_chess960_ignore_three_check_extension() {
    let standard: StandardChess =
        fen!("rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 3+3 0 3");
    let chess960: Chess960 =
        fen!("rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 3+3 0 3");

    assert_eq!(standard.get_en_passant(), Some(square!("f6")));
    assert_eq!(chess960.get_en_passant(), Some(square!("f6")));
    assert_eq!(standard.get_halfmove_clock(), 0);
    assert_eq!(chess960.get_fullmove_number(), 3);
}

#[test]
fn pgn_rejects_malformed_three_check_extension() {
    let result: Result<ThreeCheckChess, _> = chess_lab::parsing::pgn::parse_pgn(
        "[Variant \"Three-check\"]\n[FEN \"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 4+3 0 1\"]\n1. e4",
    );

    assert!(result.is_err());
}

#[test]
fn pgn_macro_constructs_the_inferred_type() {
    const MOVES: &str = "1. e4 e5 2. Nf3 Nc6";

    let input: &str = pgn!("1. e4 e5 2. Nf3 Nc6");
    assert_eq!(input, MOVES);

    let game: Game = pgn!("1. e4 e5 2. Nf3 Nc6");
    assert!(game.pgn().contains(MOVES));

    let standard: StandardChess = pgn!("1. e4 e5 2. Nf3 Nc6");
    assert!(standard.pgn().contains(MOVES));

    let chess960: Chess960 = pgn!("[Variant \"Chess960\"]\n1. e4 e5 2. Nf3 Nc6");
    assert!(chess960.pgn().contains(MOVES));

    let three_check: ThreeCheckChess = pgn!("[Variant \"Three-check\"]\n1. e4 e5 2. Nf3 Nc6");
    assert!(three_check.pgn().contains(MOVES));
}

#[test]
fn pgn_macro_uses_embedded_fen() {
    let game: Game = pgn!("[FEN \"4k3/8/8/8/8/8/4P3/4K3 w - - 0 1\"]\n1. e4");
    assert_eq!(game.fen(), "4k3/8/8/8/4P3/8/8/4K3 b - - 0 1");
}

#[test]
fn pgn_macro_accepts_extended_fen_for_variants() {
    let standard: StandardChess =
        pgn!("[FEN \"rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 3+3 0 3\"]\n1. d3");
    let chess960: Chess960 = pgn!(
        "[Variant \"Chess960\"]\n[FEN \"rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 3+3 0 3\"]\n1. d3"
    );
    let three_check: ThreeCheckChess = pgn!(
        "[Variant \"Three-check\"]\n[FEN \"rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 2+1 0 3\"]\n1. d3"
    );

    assert_eq!(standard.get_en_passant(), None);
    assert_eq!(chess960.get_en_passant(), None);
    assert_eq!(three_check.get_en_passant(), None);
    assert_eq!(three_check.checks, (2, 1));
}
