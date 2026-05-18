use std::fmt::Display;

use crate::{
    core::{piece_movement, Color, Piece, PieceType, Square},
    errors::{
        FenError, SquareBetweenError, SquareEmptyError, SquareOccupiedError, UnalignedSquaresError,
    },
    parsing::fen::parse_minified_fen,
    utils::movements::{diagonal_movement, linear_movement},
};

/// A struct that represents a chess board
/// The board is represented by bitboards of each piece (color and type)
///
#[derive(Debug, Clone)]
pub struct Board {
    /// Bitboard of white pawns
    wpawns: u64,
    /// Bitboard of black pawns
    bpawns: u64,
    /// Bitboard of white knights
    wknights: u64,
    /// Bitboard of black knights
    bknights: u64,
    /// Bitboard of white bishops
    wbishops: u64,
    /// Bitboard of black bishops
    bbishops: u64,
    /// Bitboard of white rooks
    wrooks: u64,
    /// Bitboard of black rooks
    brooks: u64,
    /// Bitboard of white queens
    wqueens: u64,
    /// Bitboard of black queens
    bqueens: u64,
    /// Bitboard of white kings
    wkings: u64,
    /// Bitboard of black kings
    bkings: u64,
}

impl Default for Board {
    /// Creates a new board with the default starting position
    ///
    /// # Returns
    /// A new board with the default starting position
    ///
    fn default() -> Board {
        Board {
            wpawns: 0x000000000000FF00,
            bpawns: 0x00FF000000000000,
            wknights: 0x0000000000000042,
            bknights: 0x4200000000000000,
            wbishops: 0x0000000000000024,
            bbishops: 0x2400000000000000,
            wrooks: 0x0000000000000081,
            brooks: 0x8100000000000000,
            wqueens: 0x0000000000000008,
            bqueens: 0x0800000000000000,
            wkings: 0x0000000000000010,
            bkings: 0x1000000000000000,
        }
    }
}

impl Board {
    /// Creates a new board from a FEN string
    ///
    /// # Arguments
    /// * `fen`: A FEN string representing the board
    ///
    /// # Returns
    /// * `Ok(Board)`: A new board with the position represented by the FEN string
    /// * `Err(FenError)`: If the FEN string is invalid
    ///
    pub fn new(fen: &str) -> Result<Board, FenError> {
        Board::from_fen(fen)
    }

    /// Creates a new empty board
    ///
    /// # Returns
    /// A new empty board
    ///
    pub fn empty() -> Board {
        Board {
            wpawns: 0,
            bpawns: 0,
            wknights: 0,
            bknights: 0,
            wbishops: 0,
            bbishops: 0,
            wrooks: 0,
            brooks: 0,
            wqueens: 0,
            bqueens: 0,
            wkings: 0,
            bkings: 0,
        }
    }

    /// Creates a new board from a FEN string
    ///
    /// # Arguments
    /// * `fen`: A FEN string representing the board
    ///
    /// # Returns
    /// A `Result<Board, FenError>` object
    /// * `Ok(Board)`: A new board with the position represented by the FEN string
    /// * `Err(FenError)`: If the FEN string is invalid
    ///
    pub fn from_fen(fen: &str) -> Result<Board, FenError> {
        parse_minified_fen(fen)
    }

    /// Checks if a square is occupied by a piece
    ///
    /// # Arguments
    /// * `sqr`: The square to check
    ///
    /// # Returns
    /// Whether the square is occupied by a piece
    ///
    pub fn is_ocupied(&self, sqr: &Square) -> bool {
        let bit = sqr.to_bitboard();
        (self.wpawns
            | self.bpawns
            | self.wknights
            | self.bknights
            | self.wbishops
            | self.bbishops
            | self.wrooks
            | self.brooks
            | self.wqueens
            | self.bqueens
            | self.wkings
            | self.bkings)
            & bit
            != 0
    }

    /// Gets the piece at a square
    ///
    /// # Arguments
    /// * `sqr`: The square to get the piece
    ///
    /// # Returns
    /// The piece at the square or None if the square is empty
    ///
    pub fn get_piece(&self, sqr: &Square) -> Option<Piece> {
        let bit = sqr.to_bitboard();

        let piece_data = [
            (self.wpawns, Color::White, PieceType::Pawn),
            (self.bpawns, Color::Black, PieceType::Pawn),
            (self.wknights, Color::White, PieceType::Knight),
            (self.bknights, Color::Black, PieceType::Knight),
            (self.wbishops, Color::White, PieceType::Bishop),
            (self.bbishops, Color::Black, PieceType::Bishop),
            (self.wrooks, Color::White, PieceType::Rook),
            (self.brooks, Color::Black, PieceType::Rook),
            (self.wqueens, Color::White, PieceType::Queen),
            (self.bqueens, Color::Black, PieceType::Queen),
            (self.wkings, Color::White, PieceType::King),
            (self.bkings, Color::Black, PieceType::King),
        ];

        match piece_data.iter().find(|(board, _, _)| *board & bit != 0) {
            Some((_, color, piece_type)) => Some(Piece::new(*color, *piece_type)),
            None => None,
        }
    }

    /// Sets a piece at a square
    ///
    /// # Arguments
    /// * `piece`: The piece to set
    /// * `sqr`: The square to set the piece
    ///
    /// # Returns
    /// * `Ok(())`: If the piece was set successfully
    /// * `Err(SquareOccupiedError)`: If the square is already occupied
    ///
    pub fn set_piece(&mut self, piece: Piece, sqr: &Square) -> Result<(), SquareOccupiedError> {
        if self.is_ocupied(sqr) {
            return Err(SquareOccupiedError::new(sqr.clone()));
        }

        let bit = sqr.to_bitboard();
        match piece.color {
            Color::White => match piece.piece_type {
                PieceType::Pawn => self.wpawns |= bit,
                PieceType::Knight => self.wknights |= bit,
                PieceType::Bishop => self.wbishops |= bit,
                PieceType::Rook => self.wrooks |= bit,
                PieceType::Queen => self.wqueens |= bit,
                PieceType::King => self.wkings |= bit,
            },
            Color::Black => match piece.piece_type {
                PieceType::Pawn => self.bpawns |= bit,
                PieceType::Knight => self.bknights |= bit,
                PieceType::Bishop => self.bbishops |= bit,
                PieceType::Rook => self.brooks |= bit,
                PieceType::Queen => self.bqueens |= bit,
                PieceType::King => self.bkings |= bit,
            },
        }
        Ok(())
    }

    /// Deletes a piece at a square
    ///
    /// # Arguments
    /// * `sqr`: The square to delete the piece
    ///
    /// # Returns
    /// * `Ok(Piece)`: The piece that was deleted
    /// * `Err(SquareEmptyError)`: If the square is empty
    ///
    pub fn delete_piece(&mut self, sqr: &Square) -> Result<Piece, SquareEmptyError> {
        let piece = match self.get_piece(&sqr) {
            Some(piece) => piece,
            None => return Err(SquareEmptyError::new(sqr.clone())),
        };

        let bit = sqr.to_bitboard();
        match piece.color {
            Color::White => match piece.piece_type {
                PieceType::Pawn => self.wpawns &= !bit,
                PieceType::Knight => self.wknights &= !bit,
                PieceType::Bishop => self.wbishops &= !bit,
                PieceType::Rook => self.wrooks &= !bit,
                PieceType::Queen => self.wqueens &= !bit,
                PieceType::King => self.wkings &= !bit,
            },
            Color::Black => match piece.piece_type {
                PieceType::Pawn => self.bpawns &= !bit,
                PieceType::Knight => self.bknights &= !bit,
                PieceType::Bishop => self.bbishops &= !bit,
                PieceType::Rook => self.brooks &= !bit,
                PieceType::Queen => self.bqueens &= !bit,
                PieceType::King => self.bkings &= !bit,
            },
        }
        Ok(piece)
    }

    /// Finds all pieces of a certain type and color
    ///
    /// # Arguments
    /// * `piece_type`: The type of the piece
    /// * `color`: The color of the piece
    ///
    /// # Returns
    /// A vector of squares of the pieces
    ///
    pub fn find(&self, piece_type: PieceType, color: Color) -> Vec<Square> {
        let bitboard;
        match color {
            Color::White => match piece_type {
                PieceType::Pawn => bitboard = self.wpawns,
                PieceType::Knight => bitboard = self.wknights,
                PieceType::Bishop => bitboard = self.wbishops,
                PieceType::Rook => bitboard = self.wrooks,
                PieceType::Queen => bitboard = self.wqueens,
                PieceType::King => bitboard = self.wkings,
            },
            Color::Black => match piece_type {
                PieceType::Pawn => bitboard = self.bpawns,
                PieceType::Knight => bitboard = self.bknights,
                PieceType::Bishop => bitboard = self.bbishops,
                PieceType::Rook => bitboard = self.brooks,
                PieceType::Queen => bitboard = self.bqueens,
                PieceType::King => bitboard = self.bkings,
            },
        }
        Square::from_bitboard(bitboard)
    }

    /// Finds all pieces of a certain color
    ///
    /// # Arguments
    /// * `color`: The color of the pieces
    ///
    /// # Returns
    /// A vector of squares of the pieces
    ///
    pub fn find_all(&self, color: Color) -> Vec<Square> {
        let bitboard = match color {
            Color::White => {
                self.wpawns
                    | self.wknights
                    | self.wbishops
                    | self.wrooks
                    | self.wqueens
                    | self.wkings
            }
            Color::Black => {
                self.bpawns
                    | self.bknights
                    | self.bbishops
                    | self.brooks
                    | self.bqueens
                    | self.bkings
            }
        };
        Square::from_bitboard(bitboard)
    }

    /// Moves a piece from one square to another
    ///
    /// # Arguments
    /// * `from`: The square to move the piece from
    /// * `to`: The square to move the piece to
    ///
    /// # Returns
    /// * `Ok(())`: If the piece was moved successfully
    /// * `Err(SquareEmptyError)`: If the start square is empty
    ///
    pub fn move_piece(&mut self, from: &Square, to: &Square) -> Result<(), SquareEmptyError> {
        let piece = self.delete_piece(from)?;

        self.delete_piece(to).ok();

        self.set_piece(piece, to).unwrap(); // safe unwrap
        Ok(())
    }

    /// Checks if a square is attacked by a certain color
    ///
    /// # Arguments
    /// * `sqr`: The square to check
    /// * `color`: The color of the attacking pieces
    ///
    /// # Returns
    /// Whether the square is attacked or not
    ///
    pub fn is_attacked(&self, sqr: Square, color: Color) -> bool {
        let pieces = self.find_all(color);
        for piece in pieces {
            if self.is_attacking(&piece, &sqr).unwrap() {
                // safe unwrap (depends on find_all method)
                return true;
            }
        }
        false
    }

    /// Checks if a piece can move without considering checks
    ///
    /// # Arguments
    /// * `start_sqr`: The square of the piece to move
    /// * `end_sqr`: The square of the piece to capture
    ///
    /// # Returns
    /// * `Ok(bool)`: Whether the piece can move acording to its movement rules
    /// * `Err(SquareEmptyError)`: If the start square is empty
    ///
    pub fn can_move(&self, start_sqr: &Square, end_sqr: &Square) -> Result<bool, SquareEmptyError> {
        let piece = self
            .get_piece(start_sqr)
            .ok_or(SquareEmptyError::new(start_sqr.clone()))?;

        let captured_piece = self.get_piece(end_sqr);
        match captured_piece {
            Some(captured_piece) => {
                if captured_piece.color == piece.color {
                    return Ok(false);
                }
            }
            None => (),
        }

        if piece_movement(&piece, start_sqr, end_sqr) {
            return match piece.piece_type {
                PieceType::Pawn => {
                    if start_sqr.file == end_sqr.file {
                        return Ok(!self.piece_between(start_sqr, end_sqr).unwrap()
                            && captured_piece.is_none()); // safe unwrap (depends on piece_movement)
                    }
                    Ok(captured_piece.is_some())
                }
                PieceType::Knight | PieceType::King => Ok(true),
                PieceType::Bishop | PieceType::Rook | PieceType::Queen => {
                    Ok(!self.piece_between(start_sqr, end_sqr).unwrap()) // safe unwrap (depends on piece_movement)
                }
            };
        }
        Ok(false)
    }

    /// Checks if a piece in a squre is attacking a square
    /// The function does not check if the move is legal
    /// It only checks if the piece is attacking the square according to its movement rules
    ///
    /// # Arguments
    /// * `start_sqr`: The square of the piece to move
    /// * `end_sqr`: The square of the piece to capture
    ///
    /// # Returns
    /// * `Ok(bool)`: Whether the piece is attacking the square
    /// * `Err(SquareEmptyError)`: If the start square is empty
    ///
    pub fn is_attacking(
        &self,
        start_sqr: &Square,
        end_sqr: &Square,
    ) -> Result<bool, SquareEmptyError> {
        let piece = self
            .get_piece(start_sqr)
            .ok_or(SquareEmptyError::new(start_sqr.clone()))?;

        if !piece_movement(&piece, start_sqr, end_sqr) {
            return Ok(false);
        }
        Ok(match piece.piece_type {
            PieceType::Pawn => diagonal_movement(start_sqr, end_sqr),
            PieceType::Knight | PieceType::King => true,
            PieceType::Bishop | PieceType::Rook | PieceType::Queen => {
                !self.piece_between(start_sqr, end_sqr).unwrap() // safe unwrap (depends on piece_movement)
            }
        })
    }

    /// Checks if there is a piece between two squares
    ///
    /// # Arguments
    /// * `from`: The starting square
    /// * `to`: The ending square
    ///
    /// # Returns
    /// * `Ok(bool)`: Whether there is a piece between the two squares
    /// * `Err(SquareBetweenError)`: If the squares are not aligned
    ///
    pub fn piece_between(&self, from: &Square, to: &Square) -> Result<bool, SquareBetweenError> {
        if !linear_movement(from, to) && !diagonal_movement(from, to) {
            return Err(SquareBetweenError::from(UnalignedSquaresError::new(
                *from, *to,
            )));
        }

        let direction = from.direction(to);
        let mut sqr = from.to_owned();

        for _ in 0..7 {
            sqr = &sqr + direction;
            if sqr == *to {
                break;
            }
            if self.is_ocupied(&sqr) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

pub struct BoardIter<'a> {
    board: &'a Board,
    idx: u8,
}

impl<'a> BoardIter<'a> {
    pub fn new(board: &'a Board) -> Self {
        Self { board, idx: 0 }
    }
}

impl<'a> Iterator for BoardIter<'a> {
    type Item = (Square, Option<Piece>);

    fn next(&mut self) -> Option<Self::Item> {
        if self.idx >= 64 {
            return None;
        }

        let rank = 7 - (self.idx / 8);
        let file = self.idx % 8;
        self.idx += 1;

        let sqr = Square { file, rank };
        let piece = self.board.get_piece(&sqr);

        Some((sqr, piece))
    }
}

impl<'a> IntoIterator for &'a Board {
    type Item = (Square, Option<Piece>);
    type IntoIter = BoardIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        BoardIter::new(self)
    }
}

impl Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut board = String::new();
        let mut current_rank = 7;
        let mut empty = 0;

        for (sqr, piece) in self {
            if sqr.rank != current_rank {
                if empty > 0 {
                    board.push_str(&empty.to_string());
                    empty = 0;
                }
                board.push('/');
                current_rank = sqr.rank;
            }

            match piece {
                Some(piece) => {
                    if empty > 0 {
                        board.push_str(&empty.to_string());
                        empty = 0;
                    }
                    board.push_str(&piece.to_string());
                }
                None => empty += 1,
            }
        }

        if empty > 0 {
            board.push_str(&empty.to_string());
        }

        write!(f, "{}", board)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Color, Piece, PieceType, Square};

    #[test]
    fn test_default() {
        let board = Board::default();
        assert_eq!(
            board.to_string(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR"
        );
    }

    #[test]
    fn test_from_fen() {
        let board = Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR").unwrap();
        assert_eq!(
            board.to_string(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR"
        );
    }

    #[test]
    fn test_to_fen() {
        let board = Board::default();
        assert_eq!(
            board.to_string(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR"
        );
    }

    #[test]
    fn test_set_piece() {
        let mut board = Board::default();
        let sqr = Square::new(4, 2).unwrap();
        let piece = Piece::new(Color::White, PieceType::Pawn);
        board.set_piece(piece, &sqr).unwrap();
        assert_eq!(
            board.to_string(),
            "rnbqkbnr/pppppppp/8/8/8/4P3/PPPPPPPP/RNBQKBNR"
        );
    }

    #[test]
    fn test_set_piece_occupied() {
        let mut board = Board::default();
        let sqr = Square::new(0, 1).unwrap();
        let piece = Piece::new(Color::White, PieceType::Pawn);
        let result = board.set_piece(piece, &sqr);
        assert!(result.is_err());
    }

    #[test]
    fn test_delete_piece() {
        let mut board = Board::default();
        let sqr = Square::new(0, 0).unwrap();
        board.delete_piece(&sqr).unwrap();
        assert_eq!(
            board.to_string(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/1NBQKBNR"
        );
    }

    #[test]
    fn test_get_piece() {
        let board = Board::default();
        let sqr = Square::new(0, 0).unwrap();
        let piece = board.get_piece(&sqr).unwrap();
        assert_eq!(piece.to_string(), "R");
    }

    #[test]
    fn test_is_ocupied() {
        let board = Board::default();
        let sqr = Square::new(0, 0).unwrap();
        assert!(board.is_ocupied(&sqr));

        let sqr = Square::new(0, 2).unwrap();
        assert!(!board.is_ocupied(&sqr));
    }

    #[test]
    fn test_find() {
        let board = Board::default();
        let pieces = board.find(PieceType::Pawn, Color::White);
        assert_eq!(pieces.len(), 8);
    }

    #[test]
    fn test_find_all() {
        let board = Board::default();
        let pieces = board.find_all(Color::White);
        assert_eq!(pieces.len(), 16);
    }

    #[test]
    fn test_move_piece() {
        let mut board = Board::default();
        let from = Square::new(4, 1).unwrap();
        let to = Square::new(4, 3).unwrap();
        board.move_piece(&from, &to).unwrap();
        assert_eq!(
            board.to_string(),
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR"
        );
    }

    #[test]
    fn test_is_attacked() {
        let board = Board::default();

        let sqr = Square::from_string("e3").unwrap();
        assert!(board.is_attacked(sqr, Color::White));

        let sqr = Square::from_string("e4").unwrap();
        assert!(!board.is_attacked(sqr, Color::White));
    }

    #[test]
    fn test_piece_between() {
        let board = Board::default();
        let from = Square::new(0, 0).unwrap();
        let to = Square::new(0, 6).unwrap();
        assert!(board.piece_between(&from, &to).unwrap());
    }
}
