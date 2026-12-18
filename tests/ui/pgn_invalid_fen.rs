use chess_lab::parsing::pgn;

fn main() {
    let _ = pgn!("[FEN \"not a FEN\"]\n1. e4");
}
