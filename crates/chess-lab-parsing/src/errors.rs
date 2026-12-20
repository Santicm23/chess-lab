use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParsingSquareError {
    #[error("Invalid square: '{0}'. Expected format like 'e4'.")]
    InvalidSquare(String),

    #[error("Invalid file in square: '{0}'. Expected a-h.")]
    InvalidFile(String),

    #[error("Invalid rank in square: '{0}'. Expected 1-8.")]
    InvalidRank(String),
}

/// Errors returned when validating a FEN string.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParsingFenError {
    #[error(
        "FEN must have 6 or 7 space-separated fields, found {0}.\nExpected: <pieces> <turn> <castling> <en-passant> [<checks>] <halfmove> <fullmove>"
    )]
    InvalidFenStructure(usize),

    #[error("Three-check FEN check field must be '<white>+<black>', got '{0}'")]
    InvalidThreeCheckField(String),

    #[error("Three-check remaining checks must be between 0 and 3, got '{0}'")]
    InvalidThreeCheckCount(String),

    #[error("Piece placement must have 8 ranks separated by '/', found {0}")]
    InvalidRanks(usize),

    #[error("Invalid character '{0}' in rank {1} ('{2}')")]
    InvalidPieceCharacter(char, usize, String),

    #[error("Rank {rank} ('{value}') has {count} squares, expected 8")]
    InvalidRankSize {
        rank: usize,
        value: String,
        count: u32,
    },

    #[error("Position must have exactly 1 white king ('K'), found {0}")]
    WhiteKingCount(u32),

    #[error("Position must have exactly 1 black king ('k'), found {0}")]
    BlackKingCount(u32),

    #[error("Active color must be 'w' or 'b', got '{0}'")]
    InvalidActiveColor(String),

    #[error("Castling rights cannot be empty — use '-' for no rights")]
    EmptyCastlingRights,

    #[error("Invalid castling character in '{0}' — must be K, Q, k, q, or '-'")]
    InvalidCastlingRights(String),

    #[error("Duplicate castling right '{0}' in castling field")]
    DuplicateCastlingRight(char),

    #[error("En passant square must be like 'e3' or '-', got '{0}'")]
    InvalidEnPassant(String),

    #[error("En passant square is invalid: {0}")]
    InvalidEnPassantSquare(#[from] ParsingSquareError),

    #[error("En passant rank must be 3 or 6, got '{0}'")]
    EnPassantSquareWrongRank(String),

    #[error("Halfmove clock must be a non-negative integer, got '{0}'")]
    InvalidHalfmoveClock(String),

    #[error("Halfmove clock is {0}, which exceeds 150 (the 75-move rule ceiling)")]
    HalfmoveClockTooHigh(String),

    #[error("Fullmove number must be a positive non-zero integer, got '{0}'")]
    InvalidFullmoveNumber(String),
}

/// Errors returned when parsing a SAN move.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParsingSanError {
    #[error("Invalid SAN move: '{0}'")]
    InvalidMove(String),

    #[error("Invalid promotion piece in SAN move: '{0}'")]
    InvalidPromotion(char),
}

/// Errors returned when parsing a PGN document.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParsingPgnError {
    #[error("Invalid PGN: {0}")]
    InvalidPgn(String),
}

/// Any error produced by the parsing crate.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParsingError {
    #[error(transparent)]
    Fen(#[from] ParsingFenError),

    #[error(transparent)]
    Square(#[from] ParsingSquareError),

    #[error(transparent)]
    San(#[from] ParsingSanError),

    #[error(transparent)]
    Pgn(#[from] ParsingPgnError),
}
