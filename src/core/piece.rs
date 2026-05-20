use std::fmt::{self, Display, Formatter};

use crate::{
    core::{Color, Square},
    errors::PieceReprError,
    utils::movements::{
        diagonal_movement, l_movement, linear_movement, max_movement, movement_direction,
    },
};

/// Represents the type of a chess piece
///
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum PieceType {
    /// A pawn
    Pawn,
    /// A knight
    Knight,
    /// A bishop
    Bishop,
    /// A rook
    Rook,
    /// A queen
    Queen,
    /// A king
    King,
}

impl PieceType {
    /// Gets the [piece type](PieceType) from a character
    ///
    /// # Arguments
    /// * `c`: The character to convert
    ///
    /// # Returns
    /// The [piece type](PieceType) if the character is valid, otherwise `None`
    ///
    /// # Example
    /// ```
    /// use chess_lab::core::PieceType;
    ///
    /// assert_eq!(PieceType::from_char('P'), Some(PieceType::Pawn));
    /// assert_eq!(PieceType::from_char('N'), Some(PieceType::Knight));
    /// assert_eq!(PieceType::from_char('B'), Some(PieceType::Bishop));
    /// assert_eq!(PieceType::from_char('R'), Some(PieceType::Rook));
    /// assert_eq!(PieceType::from_char('Q'), Some(PieceType::Queen));
    /// assert_eq!(PieceType::from_char('K'), Some(PieceType::King));
    ///
    /// assert_eq!(PieceType::from_char('X'), None);
    /// assert_eq!(PieceType::from_char('y'), None);
    /// assert_eq!(PieceType::from_char('p'), Some(PieceType::Pawn));
    /// ```
    ///
    pub fn from_char(c: char) -> Option<PieceType> {
        match c {
            'P' | 'p' => Some(PieceType::Pawn),
            'N' | 'n' => Some(PieceType::Knight),
            'B' | 'b' => Some(PieceType::Bishop),
            'R' | 'r' => Some(PieceType::Rook),
            'Q' | 'q' => Some(PieceType::Queen),
            'K' | 'k' => Some(PieceType::King),
            _ => None,
        }
    }

    /// Gets the character representation of the [piece type](PieceType)
    ///
    /// # Returns
    /// The character representation of the [piece type](PieceType) (uppercase)
    ///
    /// # Example
    /// ```
    /// use chess_lab::core::PieceType;
    ///
    /// assert_eq!(PieceType::Pawn.to_char(), 'P');
    /// assert_eq!(PieceType::Knight.to_char(), 'N');
    /// assert_eq!(PieceType::Bishop.to_char(), 'B');
    /// assert_eq!(PieceType::Rook.to_char(), 'R');
    /// assert_eq!(PieceType::Queen.to_char(), 'Q');
    /// assert_eq!(PieceType::King.to_char(), 'K');
    /// ```
    ///
    pub fn to_char(&self) -> char {
        match self {
            PieceType::Pawn => 'P',
            PieceType::Knight => 'N',
            PieceType::Bishop => 'B',
            PieceType::Rook => 'R',
            PieceType::Queen => 'Q',
            PieceType::King => 'K',
        }
    }
}

/// Represents a piece on the board with a color and a piece type
///
/// # Examples
/// ```
/// use chess_lab::core::{Color, PieceType, Piece};
///
/// let piece = Piece::new(Color::White, PieceType::Pawn);
///
/// assert_eq!(piece.color, Color::White);
/// assert_eq!(piece.piece_type, PieceType::Pawn);
/// assert_eq!(piece.to_string(), "P");
/// ```
///
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    /// The color of the piece
    pub color: Color,
    /// The type of the piece
    pub piece_type: PieceType,
}

impl Piece {
    /// Creates a new piece with a given color and piece type
    ///
    /// # Arguments
    /// * `color`: The color of the piece
    /// * `piece_type`: The type of the piece
    ///
    /// # Returns
    /// A new piece with the given color and piece type
    ///
    /// # Examples
    /// ```
    /// use chess_lab::core::{Color, PieceType, Piece};
    ///
    /// let piece = Piece::new(Color::White, PieceType::Pawn);
    ///
    /// assert_eq!(piece.color, Color::White);
    /// assert_eq!(piece.piece_type, PieceType::Pawn);
    /// ```
    pub fn new(color: Color, piece_type: PieceType) -> Piece {
        Piece { color, piece_type }
    }

    /// Creates a new piece from a FEN character
    ///
    /// # Arguments
    /// * `char`: The FEN character representing the piece
    ///
    /// # Returns
    /// A `Result<Piece, PieceReprError>` object
    /// * `Ok(Piece)`: The new piece
    /// * `Err(PieceReprError)`: If the FEN character is invalid
    ///
    /// # Examples
    /// ```
    /// use chess_lab::core::{Color, PieceType, Piece};
    ///
    /// let piece = Piece::from_fen('P').unwrap();
    ///
    /// assert_eq!(piece.color, Color::White);
    /// assert_eq!(piece.piece_type, PieceType::Pawn);
    /// ```
    ///
    pub fn from_fen(char: char) -> Result<Piece, PieceReprError> {
        let color = match char.is_uppercase() {
            true => Color::White,
            false => Color::Black,
        };

        let piece_type = match char.to_lowercase().to_string().as_str() {
            "p" => PieceType::Pawn,
            "n" => PieceType::Knight,
            "b" => PieceType::Bishop,
            "r" => PieceType::Rook,
            "q" => PieceType::Queen,
            "k" => PieceType::King,
            _ => return Err(PieceReprError::new(char)),
        };

        Ok(Piece::new(color, piece_type))
    }
}

impl Display for Piece {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let char = match self.piece_type {
            PieceType::Pawn => "p",
            PieceType::Knight => "n",
            PieceType::Bishop => "b",
            PieceType::Rook => "r",
            PieceType::Queen => "q",
            PieceType::King => "k",
        }
        .to_string();

        match self.color {
            Color::White => write!(f, "{}", char.to_uppercase()),
            Color::Black => write!(f, "{}", char),
        }
    }
}

/// Returns true if the movement is valid for a pawn
///
/// # Arguments
/// * `color`: The color of the pawn
/// * `start_sqr`: The starting square of the pawn
/// * `end_sqr`: The ending square of the pawn
///
/// # Returns
/// Whether the movement is valid for a pawn
///
fn pawn_movement(color: Color, start_sqr: &Square, end_sqr: &Square) -> bool {
    let direction;
    let starting_row;

    match color {
        Color::White => {
            direction = 1;
            starting_row = 1;
        }
        Color::Black => {
            direction = -1;
            starting_row = 6;
        }
    }

    if max_movement(start_sqr, end_sqr, 1) {
        movement_direction(start_sqr, end_sqr, (0, direction))
            || movement_direction(start_sqr, end_sqr, (1, direction))
            || movement_direction(start_sqr, end_sqr, (-1, direction))
    } else if max_movement(start_sqr, end_sqr, 2) {
        movement_direction(start_sqr, end_sqr, (0, direction)) && start_sqr.rank == starting_row
    } else {
        false
    }
}

/// Returns true if the movement is valid for a knight
///
/// # Arguments
/// * `start_sqr`: The starting square of the knight
/// * `end_sqr`: The ending square of the knight
///
/// # Returns
/// Whether the movement is valid for a knight
///
fn knight_movement(start_sqr: &Square, end_sqr: &Square) -> bool {
    l_movement(start_sqr, end_sqr)
}

/// Returns true if the movement is valid for a bishop
///
/// # Arguments
/// * `start_sqr`: The starting square of the bishop
/// * `end_sqr`: The ending square of the bishop
///
/// # Returns
/// Whether the movement is valid for a bishop
///
fn bishop_movement(start_sqr: &Square, end_sqr: &Square) -> bool {
    diagonal_movement(start_sqr, end_sqr)
}

/// Returns true if the movement is valid for a rook
///
/// # Arguments
/// * `start_sqr`: The starting square of the rook
/// * `end_sqr`: The ending square of the rook
///
/// # Returns
/// Whether the movement is valid for a rook
///
fn rook_movement(start_sqr: &Square, end_sqr: &Square) -> bool {
    linear_movement(start_sqr, end_sqr)
}

/// Returns true if the movement is valid for a queen
///
/// # Arguments
/// * `start_sqr`: The starting square of the queen
/// * `end_sqr`: The ending square of the queen
///
/// # Returns
/// Whether the movement is valid for a queen
///
fn queen_movement(start_sqr: &Square, end_sqr: &Square) -> bool {
    linear_movement(start_sqr, end_sqr) || diagonal_movement(start_sqr, end_sqr)
}

/// Returns true if the movement is valid for a king
///
/// # Arguments
/// * `start_sqr`: The starting square of the king
/// * `end_sqr`: The ending square of the king
///
/// # Returns
/// Whether the movement is valid for a king
///
fn king_movement(start_sqr: &Square, end_sqr: &Square) -> bool {
    max_movement(start_sqr, end_sqr, 1)
}

/// Returns the movement function for a given piece type
///
/// # Arguments
/// * `piece`: The piece to get the movement function for
/// * `start_sqr`: The starting square of the piece
/// * `end_sqr`: The ending square of the piece
///
/// # Returns
/// Whether the movement is valid for the piece
///
/// # Examples
/// ```
/// use chess_lab::core::{Color, PieceType, Square, Piece, piece_movement};
///
/// let piece = Piece::new(Color::White, PieceType::Pawn);
/// let start_sqr = Square::new(0, 1).unwrap();
/// let end_sqr = Square::new(0, 2).unwrap();
///
/// assert_eq!(piece_movement(&piece, &start_sqr, &end_sqr), true);
/// ```
///
pub fn piece_movement(piece: &Piece, start_sqr: &Square, end_sqr: &Square) -> bool {
    match piece.piece_type {
        PieceType::Pawn => pawn_movement(piece.color, start_sqr, end_sqr),
        PieceType::Knight => knight_movement(start_sqr, end_sqr),
        PieceType::Bishop => bishop_movement(start_sqr, end_sqr),
        PieceType::Rook => rook_movement(start_sqr, end_sqr),
        PieceType::Queen => queen_movement(start_sqr, end_sqr),
        PieceType::King => king_movement(start_sqr, end_sqr),
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        core::{Color, PieceType},
        parsing::square,
    };

    use super::*;

    #[test]
    fn test_from_char() {
        assert_eq!(PieceType::from_char('p'), Some(PieceType::Pawn));
        assert_eq!(PieceType::from_char('P'), Some(PieceType::Pawn));
        assert_eq!(PieceType::from_char('N'), Some(PieceType::Knight));
        assert_eq!(PieceType::from_char('n'), Some(PieceType::Knight));
        assert_eq!(PieceType::from_char('B'), Some(PieceType::Bishop));
        assert_eq!(PieceType::from_char('b'), Some(PieceType::Bishop));
        assert_eq!(PieceType::from_char('R'), Some(PieceType::Rook));
        assert_eq!(PieceType::from_char('r'), Some(PieceType::Rook));
        assert_eq!(PieceType::from_char('Q'), Some(PieceType::Queen));
        assert_eq!(PieceType::from_char('q'), Some(PieceType::Queen));
        assert_eq!(PieceType::from_char('K'), Some(PieceType::King));
        assert_eq!(PieceType::from_char('k'), Some(PieceType::King));

        assert_eq!(PieceType::from_char('X'), None);
        assert_eq!(PieceType::from_char('y'), None);
    }

    #[test]
    fn test_to_char() {
        assert_eq!(PieceType::Pawn.to_char(), 'P');
        assert_eq!(PieceType::Knight.to_char(), 'N');
        assert_eq!(PieceType::Bishop.to_char(), 'B');
        assert_eq!(PieceType::Rook.to_char(), 'R');
        assert_eq!(PieceType::Queen.to_char(), 'Q');
        assert_eq!(PieceType::King.to_char(), 'K');
    }

    #[test]
    fn test_pawn_movement() {
        assert!(pawn_movement(Color::White, &square!("e2"), &square!("e3")));
        assert!(pawn_movement(Color::White, &square!("e2"), &square!("e4")));
        assert!(pawn_movement(Color::White, &square!("e2"), &square!("d3")));
        assert!(pawn_movement(Color::White, &square!("e2"), &square!("f3")));
        assert!(pawn_movement(Color::Black, &square!("e7"), &square!("e6")));
        assert!(pawn_movement(Color::Black, &square!("e7"), &square!("e5")));
        assert!(pawn_movement(Color::Black, &square!("e7"), &square!("d6")));
        assert!(pawn_movement(Color::Black, &square!("e7"), &square!("f6")));
        assert!(!pawn_movement(Color::White, &square!("e4"), &square!("e4")));
        assert!(!pawn_movement(Color::White, &square!("e2"), &square!("e5")));
        assert!(!pawn_movement(Color::White, &square!("e2"), &square!("d4")));
        assert!(!pawn_movement(Color::White, &square!("e2"), &square!("f4")));
        assert!(!pawn_movement(Color::Black, &square!("e4"), &square!("e4")));
        assert!(!pawn_movement(Color::Black, &square!("e7"), &square!("e4")));
        assert!(!pawn_movement(Color::Black, &square!("e7"), &square!("d5")));
        assert!(!pawn_movement(Color::Black, &square!("e7"), &square!("f5")));
        assert!(!pawn_movement(Color::Black, &square!("a6"), &square!("b7")));
    }

    #[test]
    fn test_knight_movement() {
        assert!(knight_movement(&square!("e4"), &square!("f6")));
        assert!(knight_movement(&square!("e4"), &square!("g5")));
        assert!(knight_movement(&square!("e4"), &square!("g3")));
        assert!(knight_movement(&square!("e4"), &square!("f2")));
        assert!(knight_movement(&square!("e4"), &square!("d2")));
        assert!(knight_movement(&square!("e4"), &square!("c3")));
        assert!(knight_movement(&square!("e4"), &square!("c5")));
        assert!(knight_movement(&square!("e4"), &square!("d6")));
        assert!(!knight_movement(&square!("e4"), &square!("e4")));
        assert!(!knight_movement(&square!("e4"), &square!("e6")));
        assert!(!knight_movement(&square!("e4"), &square!("g6")));
        assert!(!knight_movement(&square!("e4"), &square!("g4")));
        assert!(!knight_movement(&square!("e4"), &square!("f3")));
        assert!(!knight_movement(&square!("e4"), &square!("d3")));
    }

    #[test]
    fn test_bishop_movement() {
        assert!(bishop_movement(&square!("e4"), &square!("f5")));
        assert!(bishop_movement(&square!("e4"), &square!("g6")));
        assert!(bishop_movement(&square!("e4"), &square!("h7")));
        assert!(bishop_movement(&square!("e4"), &square!("f3")));
        assert!(bishop_movement(&square!("e4"), &square!("g2")));
        assert!(bishop_movement(&square!("e4"), &square!("h1")));
        assert!(bishop_movement(&square!("e4"), &square!("d3")));
        assert!(bishop_movement(&square!("e4"), &square!("c2")));
        assert!(bishop_movement(&square!("e4"), &square!("b1")));
        assert!(bishop_movement(&square!("e4"), &square!("d5")));
        assert!(bishop_movement(&square!("e4"), &square!("c6")));
        assert!(bishop_movement(&square!("e4"), &square!("b7")));
        assert!(!bishop_movement(&square!("e4"), &square!("e4")));
        assert!(!bishop_movement(&square!("e4"), &square!("e5")));
        assert!(!bishop_movement(&square!("e4"), &square!("f6")));
        assert!(!bishop_movement(&square!("e4"), &square!("g7")));
    }

    #[test]
    fn test_rook_movement() {
        assert!(rook_movement(&square!("e4"), &square!("e5")));
        assert!(rook_movement(&square!("e4"), &square!("e6")));
        assert!(rook_movement(&square!("e4"), &square!("e7")));
        assert!(rook_movement(&square!("e4"), &square!("e8")));
        assert!(rook_movement(&square!("e4"), &square!("e3")));
        assert!(rook_movement(&square!("e4"), &square!("e2")));
        assert!(rook_movement(&square!("e4"), &square!("e1")));
        assert!(rook_movement(&square!("e4"), &square!("f4")));
        assert!(rook_movement(&square!("e4"), &square!("g4")));
        assert!(rook_movement(&square!("e4"), &square!("h4")));
        assert!(rook_movement(&square!("e4"), &square!("d4")));
        assert!(rook_movement(&square!("e4"), &square!("c4")));
        assert!(rook_movement(&square!("e4"), &square!("b4")));
        assert!(rook_movement(&square!("e4"), &square!("a4")));
        assert!(!rook_movement(&square!("e4"), &square!("e4")));
        assert!(!rook_movement(&square!("e4"), &square!("f5")));
        assert!(!rook_movement(&square!("e4"), &square!("g6")));
        assert!(!rook_movement(&square!("e4"), &square!("h7")));
        assert!(!rook_movement(&square!("e4"), &square!("d3")));
        assert!(!rook_movement(&square!("e4"), &square!("c2")));
        assert!(!rook_movement(&square!("e4"), &square!("b1")));
    }

    #[test]
    fn test_queen_movement() {
        assert!(queen_movement(&square!("e4"), &square!("f5")));
        assert!(queen_movement(&square!("e4"), &square!("g6")));
        assert!(queen_movement(&square!("e4"), &square!("h7")));
        assert!(queen_movement(&square!("e4"), &square!("f3")));
        assert!(queen_movement(&square!("e4"), &square!("g2")));
        assert!(queen_movement(&square!("e4"), &square!("h1")));
        assert!(queen_movement(&square!("e4"), &square!("d3")));
        assert!(queen_movement(&square!("e4"), &square!("c2")));
        assert!(queen_movement(&square!("e4"), &square!("b1")));
        assert!(queen_movement(&square!("e4"), &square!("d5")));
        assert!(queen_movement(&square!("e4"), &square!("c6")));
        assert!(queen_movement(&square!("e4"), &square!("b7")));
        assert!(queen_movement(&square!("e4"), &square!("e5")));
        assert!(queen_movement(&square!("e4"), &square!("e6")));
        assert!(queen_movement(&square!("e4"), &square!("e7")));
        assert!(queen_movement(&square!("e4"), &square!("e8")));
        assert!(queen_movement(&square!("e4"), &square!("e3")));
        assert!(queen_movement(&square!("e4"), &square!("e2")));
        assert!(queen_movement(&square!("e4"), &square!("e1")));
        assert!(queen_movement(&square!("e4"), &square!("f4")));
        assert!(queen_movement(&square!("e4"), &square!("g4")));
        assert!(queen_movement(&square!("e4"), &square!("h4")));
        assert!(queen_movement(&square!("e4"), &square!("d4")));
        assert!(queen_movement(&square!("e4"), &square!("c4")));
        assert!(queen_movement(&square!("e4"), &square!("b4")));
        assert!(queen_movement(&square!("e4"), &square!("a4")));
        assert!(!queen_movement(&square!("e4"), &square!("e4")));
        assert!(!queen_movement(&square!("e4"), &square!("d7")));
        assert!(!queen_movement(&square!("e4"), &square!("d1")));
        assert!(!queen_movement(&square!("e4"), &square!("f7")));
        assert!(!queen_movement(&square!("e4"), &square!("f1")));
        assert!(!queen_movement(&square!("e4"), &square!("g7")));
        assert!(!queen_movement(&square!("e4"), &square!("g1")));
        assert!(!queen_movement(&square!("e4"), &square!("h8")));
    }

    #[test]
    fn test_king_movement() {
        assert!(king_movement(&square!("e4"), &square!("f5")));
        assert!(king_movement(&square!("e4"), &square!("e5")));
        assert!(king_movement(&square!("e4"), &square!("d5")));
        assert!(king_movement(&square!("e4"), &square!("d4")));
        assert!(king_movement(&square!("e4"), &square!("d3")));
        assert!(king_movement(&square!("e4"), &square!("e3")));
        assert!(king_movement(&square!("e4"), &square!("f3")));
        assert!(king_movement(&square!("e4"), &square!("f4")));
        assert!(!king_movement(&square!("e4"), &square!("e4")));
        assert!(!king_movement(&square!("e4"), &square!("e6")));
        assert!(!king_movement(&square!("e4"), &square!("f6")));
        assert!(!king_movement(&square!("e4"), &square!("g6")));
        assert!(!king_movement(&square!("e4"), &square!("g5")));
        assert!(!king_movement(&square!("e4"), &square!("g4")));
        assert!(!king_movement(&square!("e4"), &square!("g3")));
        assert!(!king_movement(&square!("e4"), &square!("f2")));
        assert!(!king_movement(&square!("e4"), &square!("e2")));
        assert!(!king_movement(&square!("e4"), &square!("d2")));
        assert!(!king_movement(&square!("e4"), &square!("d6")));
    }

    #[test]
    fn test_from_fen() {
        let wpawn = Piece::from_fen('P').unwrap();
        assert_eq!(wpawn.color, Color::White);
        assert_eq!(wpawn.piece_type, PieceType::Pawn);

        let bpawn = Piece::from_fen('p').unwrap();
        assert_eq!(bpawn.color, Color::Black);
        assert_eq!(bpawn.piece_type, PieceType::Pawn);

        let wrook = Piece::from_fen('R').unwrap();
        assert_eq!(wrook.color, Color::White);
        assert_eq!(wrook.piece_type, PieceType::Rook);

        let brook = Piece::from_fen('r').unwrap();
        assert_eq!(brook.color, Color::Black);
        assert_eq!(brook.piece_type, PieceType::Rook);

        let wknight = Piece::from_fen('N').unwrap();
        assert_eq!(wknight.color, Color::White);
        assert_eq!(wknight.piece_type, PieceType::Knight);

        let bknight = Piece::from_fen('n').unwrap();
        assert_eq!(bknight.color, Color::Black);
        assert_eq!(bknight.piece_type, PieceType::Knight);

        let wbishop = Piece::from_fen('B').unwrap();
        assert_eq!(wbishop.color, Color::White);
        assert_eq!(wbishop.piece_type, PieceType::Bishop);

        let bbishop = Piece::from_fen('b').unwrap();
        assert_eq!(bbishop.color, Color::Black);
        assert_eq!(bbishop.piece_type, PieceType::Bishop);

        let wqueen = Piece::from_fen('Q').unwrap();
        assert_eq!(wqueen.color, Color::White);
        assert_eq!(wqueen.piece_type, PieceType::Queen);

        let bqueen = Piece::from_fen('q').unwrap();
        assert_eq!(bqueen.color, Color::Black);
        assert_eq!(bqueen.piece_type, PieceType::Queen);

        let wking = Piece::from_fen('K').unwrap();
        assert_eq!(wking.color, Color::White);
        assert_eq!(wking.piece_type, PieceType::King);

        let bking = Piece::from_fen('k').unwrap();
        assert_eq!(bking.color, Color::Black);
        assert_eq!(bking.piece_type, PieceType::King);
    }

    #[test]
    fn test_from_fen_invalid() {
        let result = Piece::from_fen('X');
        assert!(result.is_err());
    }

    #[test]
    fn test_to_fen() {
        let wpawn = Piece {
            color: Color::White,
            piece_type: PieceType::Pawn,
        };
        assert_eq!(wpawn.to_string(), String::from("P"));

        let bpawn = Piece {
            color: Color::Black,
            piece_type: PieceType::Pawn,
        };
        assert_eq!(bpawn.to_string(), String::from("p"));

        let wrook = Piece {
            color: Color::White,
            piece_type: PieceType::Rook,
        };
        assert_eq!(wrook.to_string(), String::from("R"));

        let brook = Piece {
            color: Color::Black,
            piece_type: PieceType::Rook,
        };
        assert_eq!(brook.to_string(), String::from("r"));

        let wknight = Piece {
            color: Color::White,
            piece_type: PieceType::Knight,
        };
        assert_eq!(wknight.to_string(), String::from("N"));

        let bknight = Piece {
            color: Color::Black,
            piece_type: PieceType::Knight,
        };
        assert_eq!(bknight.to_string(), String::from("n"));

        let wbishop = Piece {
            color: Color::White,
            piece_type: PieceType::Bishop,
        };
        assert_eq!(wbishop.to_string(), String::from("B"));

        let bbishop = Piece {
            color: Color::Black,
            piece_type: PieceType::Bishop,
        };
        assert_eq!(bbishop.to_string(), String::from("b"));

        let wqueen = Piece {
            color: Color::White,
            piece_type: PieceType::Queen,
        };
        assert_eq!(wqueen.to_string(), String::from("Q"));

        let bqueen = Piece {
            color: Color::Black,
            piece_type: PieceType::Queen,
        };
        assert_eq!(bqueen.to_string(), String::from("q"));

        let wking = Piece {
            color: Color::White,
            piece_type: PieceType::King,
        };
        assert_eq!(wking.to_string(), String::from("K"));

        let bking = Piece {
            color: Color::Black,
            piece_type: PieceType::King,
        };
        assert_eq!(bking.to_string(), String::from("k"));
    }
}
