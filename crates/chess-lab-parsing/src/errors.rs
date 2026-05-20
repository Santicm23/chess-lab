use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum ParsingSquareError {
    #[error("Invalid square: '{0}'. Expected format like 'e4'.")]
    InvalidSquare(String),

    #[error("Invalid file in square: '{0}'. Expected a-h.")]
    InvalidFile(String),

    #[error("Invalid rank in square: '{0}'. Expected 1-8.")]
    InvalidRank(String),
}

/// An error that occurs when parsing a FEN string
///
#[derive(Debug, Error, PartialEq)]
pub enum ParsingFenError {
    #[error(
        "FEN must have 6 space-separated fields, found {0}.\n\
     Expected: <pieces> <turn> <castling> <en-passant> <halfmove> <fullmove>"
    )]
    InvalidFenStructure(usize),

    #[error("piece placement must have 8 ranks separated by '/', found {0}")]
    InvalidRanks(usize),

    #[error("Invalid character '{0}' in rank {1} ('{2}')")]
    InvalidPieceCharacter(char, usize, String),

    #[error("There must be 0 or 1 white kings, found {0}.")]
    WhiteKingCountExceeded(u32),

    #[error("There must be 0 or 1 black kings, found {0}.")]
    BlackKingCountExceeded(u32),

    #[error("Invalid active color: '{0}'. Expected 'w' or 'b'.")]
    InvalidActiveColor(String),

    #[error("Castling rights cannot be empty, use '-' for no rights")]
    EmptyCastlingRights,

    #[error("Invalid castling rights: '{0}'. Expected combination of 'K', 'Q', 'k', 'q' or '-'.")]
    InvalidCastlingRights(String),

    #[error("Duplicate castling right: '{0}'. Each of 'K', 'Q', 'k', 'q' can only appear once.")]
    DuplicateCastlingRight(char),

    #[error("Invalid en passant target square: '{0}'. Expected '-' or a valid square like 'e3'.")]
    InvalidEnPassant(String),

    #[error("En passant square is invalid: {0}")]
    InvalidEnPassantSquare(#[from] ParsingSquareError),

    #[error(
        "En passant square '{0}' is not on the correct rank for the active color.\n\
    (Expected rank 3 for black to move, rank 6 for white to move)"
    )]
    EnPassantSquareWrongRank(String),

    #[error("Halfmove clock must be a non-negative integer, found '{0}'.")]
    InvalidHalfmoveClock(String),

    #[error("Halfmove clock exceeds 150, found '{0}'. This is above the 75-move rule ceiling.")]
    HalfmoveClockTooHigh(String),

    #[error("Fullmove number must be a positive integer, found '{0}'.")]
    InvalidFullmoveNumber(String),
}
