use std::{collections::HashMap, fmt};

use regex::Regex;

use crate::{
    core::{
        piece_movement, CastleType, Color, DrawReason, GameStatus, Move, MoveDetails, MoveInfo,
        MoveType, PGNTree, Piece, PieceType, Square, WinReason,
    },
    errors::{FenError, MoveError},
    parsing::{fen::parse_fen, square},
};

use super::board::Board;

/// A parsed move: the piece type, the optional file/rank that disambiguates the
/// origin square, the destination square, and the type of move.
pub type ParsedMove = (PieceType, (Option<u8>, Option<u8>), Square, MoveType);

/// Represents a game of chess
/// It contains the board, the turn, the halfmove clock, the fullmove number,
/// the en passant square, the castling rights, the start position, the history,
/// a flag to indicate if the king needs to be captured, the previous positions
/// and the game status
///
/// # Example
/// ```
/// # use chess_lab::logic::Game;
/// let game = Game::default();
/// assert_eq!(game.to_string(), "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
/// ```
///
#[derive(Debug, Clone)]
pub struct Game {
    capture_king: bool,
    /// Board state for the current game.
    pub board: Board,
    /// True when it's white to move.
    pub is_white_turn: bool,
    /// Halfmove clock for the fifty-move rule.
    pub halfmove_clock: u32,
    /// Fullmove number (starts at 1).
    pub fullmove_number: u32,
    /// En passant target square, if any.
    pub en_passant: Option<Square>,
    /// Castling rights bitmask (KQkq).
    pub castling_rights: u8,
    /// Starting FEN used to initialize the game.
    pub starting_fen: String,
    /// PGN tree storing move history and variations.
    pub history: PGNTree<Move>,
    /// Reduced FEN positions for repetition tracking.
    pub prev_positions: HashMap<String, u32>,
    /// Current game status.
    pub status: GameStatus,
}

impl Default for Game {
    /// Creates a new game with the default values
    ///
    /// # Example
    /// ```
    /// # use chess_lab::logic::Game;
    /// let game = Game::default();
    /// assert_eq!(game.to_string(), "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    /// ```
    ///
    fn default() -> Game {
        let fen = String::from("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        let mut map = HashMap::new();
        map.insert(
            String::from("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -"),
            1,
        );

        Game {
            board: Board::default(),
            is_white_turn: true,
            castling_rights: 0b1111,
            en_passant: None,
            halfmove_clock: 0,
            fullmove_number: 1,
            starting_fen: fen,
            history: PGNTree::default(),
            capture_king: false,
            prev_positions: map,
            status: GameStatus::InProgress,
        }
    }
}

impl Game {
    /// Creates a new game
    ///
    /// # Arguments
    /// * `fen`: A string slice that holds the FEN representation of the game
    /// * `capture_king`: A boolean that indicates if the king needs to be captured
    ///
    /// # Returns
    /// * `Ok(Game)`: A new game
    /// * `Err(FenError)`: An error if the FEN is invalid
    ///
    /// # Example
    /// ```
    /// # use chess_lab::logic::Game;
    /// let game = Game::new("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1", true).unwrap();
    /// assert_eq!(game.to_string(), "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    /// ```
    ///
    pub fn new(fen: &str, capture_king: bool) -> Result<Game, FenError> {
        let mut game = Game::from_fen(fen)?;

        game.capture_king = capture_king;

        Ok(game)
    }

    /// Creates a new game from a FEN string
    ///
    /// # Arguments
    /// * `fen`: A string slice that holds the FEN representation of the game
    ///
    /// # Returns
    /// * `Ok(Game)`: A new game
    /// * `Err(FenError)`: An error if the FEN is invalid
    ///
    /// # Example
    /// ```
    /// # use chess_lab::logic::Game;
    /// let game = Game::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
    /// assert_eq!(game.to_string(), "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    /// ```
    ///
    pub fn from_fen(fen: &str) -> Result<Game, FenError> {
        let mut game = parse_fen(fen)?;
        game.history.add_metadata("FEN", fen).unwrap();
        game.history
            .add_metadata("Variant", "From Position")
            .unwrap();
        Ok(game)
    }

    /// Returns the variant of the game
    ///
    /// # Returns
    /// A string that holds the variant of the game
    ///
    /// # Example
    ///
    /// ```
    /// # use chess_lab::logic::Game;
    /// let game = Game::default();
    /// assert_eq!(game.get_variant(), "Standard");
    /// ```
    ///
    pub fn get_variant(&self) -> String {
        match self.history.variant.clone() {
            Some(variant) => variant,
            None => String::from("Standard"),
        }
    }

    /// Moves a piece on the board
    ///
    /// # Arguments
    /// * `move_str`: A string slice that holds the move
    ///
    /// # Returns
    /// * `Ok(GameStatus)`: The status of the game after the move
    /// * `Err(MoveError)`: An error if the move is invalid
    ///
    /// # Example
    /// ```
    /// # use chess_lab::logic::Game;
    /// let mut game = Game::default();
    /// game.move_piece("e4").unwrap();
    /// assert_eq!(game.to_string(), "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1");
    /// ```
    ///
    pub fn move_piece(&mut self, move_str: &str) -> Result<GameStatus, MoveError> {
        if self.status != GameStatus::InProgress {
            return Ok(self.status);
        }

        let (piece_type, start_sqr_info, end_sqr, move_type) = self.parse_move(move_str)?;
        let color = if self.is_white_turn {
            Color::White
        } else {
            Color::Black
        };

        let ambiguity =
            self.move_ambiguity(piece_type, color, start_sqr_info, &end_sqr, &move_type);

        let sqrs = self.find_pieces(piece_type, color, start_sqr_info, &end_sqr, &move_type);

        let start_sqr = match sqrs.len() {
            0 => return Err(MoveError::Illegal(move_str.to_string())),
            1 => sqrs[0],
            _ => {
                return Err(MoveError::Ambiguous(move_str.to_string()));
            }
        };

        let mut rook_start: Option<Square> = None;
        let mut captured_piece: Option<PieceType> =
            self.board.get_piece(&end_sqr).map(|p| p.piece_type);

        match self.board.move_piece(&start_sqr, &end_sqr) {
            Ok(_) => {
                match &move_type {
                    MoveType::Castle { side } => {
                        let rook_end = match side {
                            CastleType::KingSide => Square {
                                file: 5,
                                rank: start_sqr.rank,
                            },
                            CastleType::QueenSide => Square {
                                file: 3,
                                rank: start_sqr.rank,
                            },
                        };

                        let rooks = self.board.find(PieceType::Rook, color);

                        for rook in rooks {
                            match side {
                                CastleType::KingSide => {
                                    if rook.file > start_sqr.file && rook.rank == start_sqr.rank {
                                        rook_start = Some(rook);
                                        self.board.move_piece(&rook, &rook_end).unwrap();
                                        break;
                                    }
                                }
                                CastleType::QueenSide => {
                                    if rook.file < start_sqr.file && rook.rank == start_sqr.rank {
                                        rook_start = Some(rook);
                                        self.board.move_piece(&rook, &rook_end).unwrap();
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    MoveType::EnPassant => {
                        let captured_sqr = Square {
                            file: end_sqr.file,
                            rank: start_sqr.rank,
                        };
                        captured_piece =
                            Some(self.board.delete_piece(&captured_sqr).unwrap().piece_type);
                    }
                    MoveType::Normal {
                        capture: _,
                        promotion: Some(piece_type),
                    } => {
                        self.board.delete_piece(&end_sqr).unwrap();
                        self.board
                            .set_piece(Piece::new(color, piece_type.to_owned()), &end_sqr)
                            .unwrap();
                    }
                    _ => {}
                }

                self.update_rules(
                    Move::new(
                        Piece::new(color, piece_type),
                        start_sqr,
                        end_sqr,
                        move_type,
                        MoveDetails {
                            captured_piece,
                            rook_from: rook_start,
                            ambiguity,
                            check: false,
                            checkmate: false,
                        },
                    )
                    .map_err(|e| MoveError::Invalid(e.error))?,
                );

                Ok(self.status)
            }
            Err(_) => unreachable!(),
        }
    }

    /// Returns the FEN representation of the game
    ///
    /// # Returns
    /// A string that holds the FEN representation of the game
    ///
    /// # Example
    /// ```
    /// use chess_lab::logic::Game;
    ///
    /// let game = Game::default();
    /// assert_eq!(game.fen(), "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    /// ```
    ///
    pub fn fen(&self) -> String {
        let mut fen = String::new();
        fen.push_str(&self.board.to_string());
        fen.push(' ');
        fen.push(if self.is_white_turn { 'w' } else { 'b' });
        fen.push(' ');
        if self.castling_rights == 0 {
            fen.push('-');
        } else {
            if self.castling_rights & 0b1000 != 0 {
                fen.push('K');
            }
            if self.castling_rights & 0b0100 != 0 {
                fen.push('Q');
            }
            if self.castling_rights & 0b0010 != 0 {
                fen.push('k');
            }
            if self.castling_rights & 0b0001 != 0 {
                fen.push('q');
            }
        }
        fen.push(' ');
        fen.push_str(
            &self
                .en_passant
                .as_ref()
                .map_or(String::from("-"), |sqr| sqr.to_string()),
        );
        fen.push(' ');
        fen.push_str(&self.halfmove_clock.to_string());
        fen.push(' ');
        fen.push_str(&self.fullmove_number.to_string());

        fen
    }

    /// Undoes the last move
    ///
    /// # Example
    /// ```
    /// use chess_lab::logic::Game;
    ///
    /// let mut game = Game::default();
    /// game.move_piece("e4").unwrap();
    /// game.undo();
    /// assert_eq!(game.fen(), "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    /// ```
    ///
    pub fn undo(&mut self) {
        let mov = self.history.get_move();

        let mov = if let Some(val) = mov { val } else { return };
        let info = self.history.get_move_info().unwrap();

        self.board.move_piece(&mov.to, &mov.from).unwrap();

        match mov.move_type {
            MoveType::Normal {
                capture: true,
                promotion,
            } => {
                self.board
                    .set_piece(
                        Piece::new(mov.piece.color.opposite(), mov.captured_piece.unwrap()),
                        &mov.to,
                    )
                    .unwrap();
                if promotion.is_some() {
                    self.board.delete_piece(&mov.from).unwrap();
                    self.board
                        .set_piece(Piece::new(mov.piece.color, PieceType::Pawn), &mov.from)
                        .unwrap();
                }
            }
            MoveType::EnPassant => {
                let captured_sqr = Square {
                    file: mov.to.file,
                    rank: mov.from.rank,
                };
                self.board
                    .set_piece(
                        Piece::new(mov.piece.color.opposite(), mov.captured_piece.unwrap()),
                        &captured_sqr,
                    )
                    .unwrap();
            }
            MoveType::Castle { side } => {
                let rook_from = mov.rook_from.unwrap();
                let rook_to = match side {
                    CastleType::KingSide => Square {
                        file: 5,
                        rank: mov.to.rank,
                    },
                    CastleType::QueenSide => Square {
                        file: 3,
                        rank: mov.to.rank,
                    },
                };
                self.board.move_piece(&rook_to, &rook_from).unwrap();
            }
            _ => {}
        }

        self.is_white_turn = !self.is_white_turn;

        self.halfmove_clock = info.halfmove_clock;
        self.fullmove_number = info.fullmove_number;
        self.en_passant = info.en_passant;
        self.castling_rights = info.castling_rights;
        self.status = info.game_status;
        self.prev_positions = info.prev_positions;

        self.history.prev_move();
    }

    /// Redoes the last undone move
    ///
    /// # Example
    /// ```
    /// use chess_lab::logic::Game;
    ///
    /// let mut game = Game::default();
    /// game.move_piece("e4").unwrap();
    /// game.undo();
    /// game.redo();
    ///
    /// assert_eq!(game.fen(), "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1");
    /// ```
    ///
    pub fn redo(&mut self) {
        let mov = self.history.next_move();
        let mov = if let Some(val) = mov { val } else { return };

        self.history.prev_move();

        self.move_piece(mov.to_string().as_str()).unwrap();
    }

    /// Redoes the nth variation of the last undone move
    ///
    /// # Arguments
    /// * `n` - The number of the variation to redo
    ///
    /// # Example
    /// ```
    /// use chess_lab::logic::Game;
    ///
    /// let mut game = Game::default();
    /// game.move_piece("e4").unwrap();
    /// game.undo();
    /// game.move_piece("d4").unwrap();
    /// game.undo();
    /// game.redo_nth(1);
    /// assert_eq!(
    ///     game.fen(),
    ///     "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1"
    /// );
    /// ```
    ///
    pub fn redo_nth(&mut self, n: u32) {
        let mov = self.history.next_move_variant(n);
        let mov = if let Some(val) = mov { val } else { return };

        self.move_piece(mov.to_string().as_str()).unwrap();
    }

    /// Returns the last move made in the game
    ///
    /// # Returns
    /// An `Option<Move>` containing the last move made in the game, or `None` if no moves have been made
    ///
    /// # Example
    /// ```
    /// use chess_lab::logic::Game;
    ///
    /// let mut game = Game::default();
    /// game.move_piece("e4").unwrap();
    ///
    /// let last_move = game.get_last_move().unwrap();
    /// assert_eq!(last_move.to_string(), "e4");
    /// ```
    ///
    pub fn get_last_move(&self) -> Option<Move> {
        self.history.get_move()
    }

    /// Returns the piece at a given square
    ///
    /// # Arguments
    /// * `sqr`: The square to get the piece from
    ///
    /// # Returns
    /// An `Option<Piece>` containing the piece at the given square, or `None` if the square is empty
    ///
    /// # Example
    /// ```
    /// use chess_lab::core::PieceType;
    /// use chess_lab::parsing::square;
    /// use chess_lab::logic::Game;
    ///
    /// let game = Game::default();
    /// let piece = game.get_piece_at(square!("e2")).unwrap();
    /// assert_eq!(piece.piece_type, PieceType::Pawn);
    /// ```
    ///
    pub fn get_piece_at(&self, sqr: Square) -> Option<Piece> {
        self.board.get_piece(&sqr)
    }

    /// Undoes all moves until the starting position
    ///
    /// # Example
    /// ```
    /// use chess_lab::logic::Game;
    ///
    /// let mut game = Game::default();
    /// game.move_piece("e4").unwrap();
    /// game.move_piece("e5").unwrap();
    /// game.start();
    ///
    /// assert_eq!(game.fen(), "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    /// ```
    ///
    pub fn start(&mut self) {
        while self.history.has_prev_move() {
            self.undo();
        }
    }

    /// Redoes all moves until the last move
    ///
    /// # Example
    /// ```
    /// use chess_lab::logic::Game;
    ///
    /// let mut game = Game::default();
    /// game.move_piece("e4").unwrap();
    /// game.move_piece("e5").unwrap();
    ///
    /// game.start();
    /// game.end();
    ///
    /// assert_eq!(game.fen(), "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2");
    /// ```
    ///
    pub fn end(&mut self) {
        while self.history.has_next_move() {
            self.redo();
        }
    }

    /// Returns the PGN of the game
    ///
    /// # Returns
    /// A string containing the PGN of the game
    ///
    /// # Example
    /// ```
    /// use chess_lab::logic::Game;
    ///
    /// let mut game = Game::default();
    /// game.move_piece("e4").unwrap();
    /// game.move_piece("e5").unwrap();
    /// println!("{}", game.pgn());
    /// ```
    ///
    pub fn pgn(&self) -> String {
        self.history.pgn()
    }

    /// Parse a move string and return the start and end sqrs
    ///
    /// # Arguments
    /// * `move_str`: A string slice that holds the move to be parsed
    ///
    /// # Returns
    /// * `Ok(ParsedMove)`: A [ParsedMove] containing the piece type, the start square, the end square and the move type
    /// * `Err(MoveError)`: An error if the move is invalid
    ///
    /// # Example
    /// ```
    /// use chess_lab::logic::Game;
    ///
    /// let game = Game::default();
    ///
    /// let parsed_move = game.parse_move("e4").unwrap();
    /// assert_eq!(parsed_move.0, chess_lab::core::PieceType::Pawn);
    /// assert_eq!(parsed_move.1, (None, None));
    /// assert_eq!(parsed_move.2.to_string(), "e4");
    /// assert_eq!(parsed_move.3, chess_lab::core::MoveType::Normal { capture: false, promotion: None });
    /// ```
    ///
    pub fn parse_move(&self, move_str: &str) -> Result<ParsedMove, MoveError> {
        let mut move_str = move_str.to_string();
        let re =
            Regex::new(r"^([PNBRQK]?[a-h]?[1-8]?x?[a-h][1-8](=[NBRQ])?|O(-O){1,2})[+#]?").unwrap();
        if !re.is_match(move_str.as_str()) || move_str.starts_with('x') {
            return Err(MoveError::Invalid(move_str));
        }

        if move_str.ends_with('+') || move_str.ends_with('#') {
            move_str.remove(move_str.len() - 1);
        }

        if move_str.starts_with('O') {
            let castle_side;
            let end_sqr;
            if move_str == "O-O" {
                if (self.castling_rights & 0b1000 == 0 || !self.is_white_turn)
                    && (self.castling_rights & 0b0010 == 0 || self.is_white_turn)
                {
                    return Err(MoveError::Invalid(move_str));
                }
                castle_side = CastleType::KingSide;
                end_sqr = if self.is_white_turn {
                    square!("g1")
                } else {
                    square!("g8")
                };
            } else if move_str == "O-O-O" {
                if (self.castling_rights & 0b0100 == 0 || !self.is_white_turn)
                    && (self.castling_rights & 0b0001 == 0 || self.is_white_turn)
                {
                    return Err(MoveError::Invalid(move_str));
                }
                castle_side = CastleType::QueenSide;

                end_sqr = if self.is_white_turn {
                    square!("c1")
                } else {
                    square!("c8")
                };
            } else {
                unreachable!()
            }
            Ok((
                PieceType::King,
                (None, None),
                end_sqr,
                MoveType::Castle { side: castle_side },
            ))
        } else {
            let start_col;
            let start_rank;
            let end_sqr;
            let promotion;
            let end_sqr_index;
            let piece = match move_str.chars().next().unwrap() {
                'N' => PieceType::Knight,
                'B' => PieceType::Bishop,
                'R' => PieceType::Rook,
                'Q' => PieceType::Queen,
                'K' => PieceType::King,
                'P' => PieceType::Pawn,
                _ => {
                    move_str = format!("P{}", move_str);
                    PieceType::Pawn
                }
            };

            if move_str.contains('=') {
                if "NBRQK".contains(move_str.chars().next().unwrap()) {
                    return Err(MoveError::Invalid(move_str));
                }

                promotion = Some(PieceType::from_char(move_str.chars().last().unwrap()).unwrap());
                end_sqr =
                    Square::from_string(&move_str[move_str.len() - 4..move_str.len() - 2]).unwrap();
                end_sqr_index = move_str.len() - 4;

                if end_sqr.rank != 0 && end_sqr.rank != 7 {
                    return Err(MoveError::Invalid(move_str));
                }
            } else {
                end_sqr = Square::from_string(&move_str[move_str.len() - 2..]).unwrap();
                end_sqr_index = move_str.len() - 2;
                promotion = None;
            }

            let capture = move_str.contains("x")
                || self.board.is_ocupied(&end_sqr)
                || self.en_passant.map_or_else(|| false, |sqr| sqr == end_sqr);

            if end_sqr_index > 1 {
                if "abcdefgh".contains(move_str.chars().nth(1).unwrap()) {
                    start_col = Some(move_str.chars().nth(1).unwrap() as u8 - b'a');
                    if "12345678".contains(move_str.chars().nth(2).unwrap()) {
                        start_rank = Some(move_str.chars().nth(2).unwrap() as u8 - b'1');
                    } else {
                        start_rank = None;
                    }
                } else if "12345678".contains(move_str.chars().nth(1).unwrap()) {
                    start_col = None;
                    start_rank = Some(move_str.chars().nth(1).unwrap() as u8 - b'1');
                } else {
                    start_col = None;
                    start_rank = None;
                }
            } else {
                start_col = None;
                start_rank = None;
            }

            if capture
                && piece == PieceType::Pawn
                && self.en_passant.map_or_else(|| false, |sqr| sqr == end_sqr)
            {
                return Ok((
                    PieceType::Pawn,
                    (start_col, start_rank),
                    end_sqr,
                    MoveType::EnPassant,
                ));
            }

            Ok((
                piece,
                (start_col, start_rank),
                end_sqr,
                MoveType::Normal { capture, promotion },
            ))
        }
    }

    /// Check if a move is legal
    ///
    /// # Arguments
    /// * `piece`: The piece being moved
    /// * `start_square`: The starting square
    /// * `end_square`: The ending square
    /// * `move_type`: The type of move being made
    ///
    /// # Returns
    /// Whether the move is legal
    ///
    pub fn is_legal(
        &self,
        piece: &Piece,
        start_sqr: &Square,
        end_sqr: &Square,
        move_type: &MoveType,
    ) -> bool {
        if piece.piece_type != PieceType::Knight && piece.piece_type != PieceType::King {
            match self.board.piece_between(start_sqr, end_sqr) {
                Ok(true) | Err(_) => return false,
                Ok(false) => (),
            }
        }
        if move_type == &MoveType::EnPassant && piece.piece_type != PieceType::Pawn {
            return false;
        }

        if let MoveType::Castle { side } = move_type {
            return self.is_castle_legal(piece, start_sqr, end_sqr, side);
        }
        if !piece_movement(piece, start_sqr, end_sqr) {
            return false;
        }
        if let MoveType::Normal {
            capture: true,
            promotion: _,
        } = move_type
        {
            if !self.board.is_ocupied(end_sqr)
                || self.board.get_piece(end_sqr).unwrap().color == piece.color
                || (piece.piece_type == PieceType::Pawn && start_sqr.file == end_sqr.file)
            {
                return false;
            }
        }
        if let MoveType::Normal {
            capture: false,
            promotion: _,
        } = move_type
        {
            if self.board.is_ocupied(end_sqr) {
                return false;
            }
        }
        if piece.piece_type == PieceType::Pawn {
            if matches!(
                move_type,
                MoveType::Normal {
                    capture: false,
                    promotion: _
                }
            ) && (self.board.get_piece(end_sqr).is_some() || start_sqr.file != end_sqr.file)
            {
                return false;
            }

            if let MoveType::Normal {
                capture: _,
                promotion: Some(_),
            } = move_type
            {
                if (piece.color == Color::White && end_sqr.rank != 7)
                    || (piece.color == Color::Black && end_sqr.rank != 0)
                {
                    return false;
                }
            }
            if let MoveType::Normal {
                capture: _,
                promotion: None,
            } = move_type
            {
                if (piece.color == Color::White && end_sqr.rank == 7)
                    || (piece.color == Color::Black && end_sqr.rank == 0)
                {
                    return false;
                }
            }

            if let MoveType::EnPassant = move_type {
                if self.en_passant.map_or_else(|| false, |sqr| sqr != *end_sqr)
                    || ((piece.color == Color::White && end_sqr.rank != 5)
                        || (piece.color == Color::Black && end_sqr.rank != 2))
                {
                    return false;
                }
            }
        }

        if self.capture_king {
            return true;
        }

        let mut board = self.board.clone();
        board.move_piece(start_sqr, end_sqr).unwrap();

        let king = board.find(PieceType::King, piece.color)[0];

        !board.is_attacked(king, piece.color.opposite())
    }

    /// Returns all the legal moves for a piece at a given square
    ///
    /// # Arguments
    /// * `sqr`: The square of the piece to get the legal moves for
    ///
    /// # Returns
    /// A vector containing all the legal moves for the piece at the given square
    ///
    /// # Example
    /// ```
    /// use chess_lab::parsing::square;
    /// use chess_lab::logic::Game;
    ///
    /// let game = Game::default();
    /// let legal_moves = game.get_legal_moves(square!("e2"));
    /// assert_eq!(legal_moves.len(), 2);
    /// assert_eq!(legal_moves[0].to_string(), "e3");
    /// assert_eq!(legal_moves[1].to_string(), "e4");
    /// ```
    ///
    pub fn get_legal_moves(&self, sqr: Square) -> Vec<Move> {
        if self.board.get_piece(&sqr).is_none() {
            return vec![];
        }

        let piece = self.board.get_piece(&sqr).unwrap();
        if piece.color
            != if self.is_white_turn {
                Color::White
            } else {
                Color::Black
            }
        {
            return vec![];
        }

        let mut moves = Vec::new();

        for file in 0..8 {
            for rank in 0..8 {
                let end_sqr = Square { file, rank };
                let move_type = MoveType::Normal {
                    capture: self
                        .board
                        .get_piece(&end_sqr)
                        .map_or_else(|| false, |p| p.color != piece.color),
                    promotion: None,
                };
                let en_passant_move_type = MoveType::EnPassant;
                let promotion_move_type = MoveType::Normal {
                    capture: self
                        .board
                        .get_piece(&end_sqr)
                        .map_or_else(|| false, |p| p.color != piece.color),
                    promotion: Some(PieceType::Queen),
                };

                if self.is_legal(&piece, &sqr, &end_sqr, &move_type) {
                    moves.push(
                        Move::new(
                            piece,
                            sqr,
                            end_sqr,
                            move_type,
                            MoveDetails {
                                captured_piece: self
                                    .board
                                    .get_piece(&end_sqr)
                                    .map(|p| p.piece_type),
                                rook_from: None,
                                ambiguity: (false, false),
                                check: false,
                                checkmate: false,
                            },
                        )
                        .unwrap(),
                    );
                } else if self.is_legal(&piece, &sqr, &end_sqr, &en_passant_move_type) {
                    moves.push(
                        Move::new(
                            piece,
                            sqr,
                            end_sqr,
                            en_passant_move_type,
                            MoveDetails {
                                captured_piece: self
                                    .board
                                    .get_piece(&end_sqr)
                                    .map(|p| p.piece_type),
                                rook_from: None,
                                ambiguity: (false, false),
                                check: false,
                                checkmate: false,
                            },
                        )
                        .unwrap(),
                    );
                } else if self.is_legal(&piece, &sqr, &end_sqr, &promotion_move_type) {
                    moves.push(
                        Move::new(
                            piece,
                            sqr,
                            end_sqr,
                            promotion_move_type,
                            MoveDetails {
                                captured_piece: self
                                    .board
                                    .get_piece(&end_sqr)
                                    .map(|p| p.piece_type),
                                rook_from: None,
                                ambiguity: (false, false),
                                check: false,
                                checkmate: false,
                            },
                        )
                        .unwrap(),
                    );
                } else if piece.piece_type == PieceType::King {
                    if self.is_legal(
                        &piece,
                        &sqr,
                        &end_sqr,
                        &MoveType::Castle {
                            side: CastleType::KingSide,
                        },
                    ) {
                        moves.push(
                            Move::new(
                                piece,
                                sqr,
                                end_sqr,
                                MoveType::Castle {
                                    side: CastleType::KingSide,
                                },
                                MoveDetails {
                                    captured_piece: self
                                        .board
                                        .get_piece(&end_sqr)
                                        .map(|p| p.piece_type),
                                    rook_from: self.get_castle_rook_sqr(CastleType::KingSide),
                                    ambiguity: (false, false),
                                    check: false,
                                    checkmate: false,
                                },
                            )
                            .unwrap(),
                        );
                    } else if self.is_legal(
                        &piece,
                        &sqr,
                        &end_sqr,
                        &MoveType::Castle {
                            side: CastleType::QueenSide,
                        },
                    ) {
                        moves.push(
                            Move::new(
                                piece,
                                sqr,
                                end_sqr,
                                MoveType::Castle {
                                    side: CastleType::QueenSide,
                                },
                                MoveDetails {
                                    captured_piece: self
                                        .board
                                        .get_piece(&end_sqr)
                                        .map(|p| p.piece_type),
                                    rook_from: self.get_castle_rook_sqr(CastleType::QueenSide),
                                    ambiguity: (false, false),
                                    check: false,
                                    checkmate: false,
                                },
                            )
                            .unwrap(),
                        );
                    }
                }
            }
        }

        moves
    }

    /// Returns the square of the rook involved in a castle move
    ///
    /// # Arguments
    /// * `side`: The side of the castle move
    ///
    /// # Returns
    /// An `Option<Square>` containing the square of the rook involved in the castle move
    ///
    /// # Example
    /// ```
    /// use chess_lab::logic::Game;
    /// use chess_lab::core::CastleType;
    ///
    /// let game = Game::default();
    /// let rook_sqr = game.get_castle_rook_sqr(CastleType::KingSide).unwrap();
    /// assert_eq!(rook_sqr.to_string(), "h1");
    /// ```
    ///
    pub fn get_castle_rook_sqr(&self, side: CastleType) -> Option<Square> {
        match side {
            CastleType::KingSide => {
                if self.is_white_turn && self.castling_rights & 0b1000 == 0 {
                    return None;
                }
                if !self.is_white_turn && self.castling_rights & 0b0010 == 0 {
                    return None;
                }
            }
            CastleType::QueenSide => {
                if self.is_white_turn && self.castling_rights & 0b0100 == 0 {
                    return None;
                }
                if !self.is_white_turn && self.castling_rights & 0b0001 == 0 {
                    return None;
                }
            }
        }

        let color = if self.is_white_turn {
            Color::White
        } else {
            Color::Black
        };

        let step = match side {
            CastleType::KingSide => 1,
            CastleType::QueenSide => -1,
        };
        let king_sqr = self.board.find(PieceType::King, color)[0];

        let mut file = king_sqr.file as i8 + step;
        while (0..8).contains(&file) {
            if let Some(piece) = self.board.get_piece(&Square {
                file: file as u8,
                rank: king_sqr.rank,
            }) {
                if piece.piece_type == PieceType::Rook && piece.color == color {
                    return Some(Square {
                        file: file as u8,
                        rank: king_sqr.rank,
                    });
                }
            }
            if step > 0 {
                file += step;
            } else {
                file -= -step;
            }
        }
        // This should never happen since the castle move should be illegal if there is no rook in the correct square
        unreachable!()
    }

    /// Returns whether the king is in check
    ///
    /// # Returns
    /// Whether the king is in check
    ///
    /// # Example
    /// ```
    /// use chess_lab::logic::Game;
    ///
    /// let mut game = Game::default();
    ///
    /// game.move_piece("c4").unwrap();
    /// game.move_piece("d6").unwrap();
    /// game.move_piece("Qa4+").unwrap();
    ///
    /// assert!(game.check());
    /// ```
    ///
    pub fn check(&self) -> bool {
        if self.capture_king {
            return false;
        }
        let color = if self.is_white_turn {
            Color::White
        } else {
            Color::Black
        };

        self.board
            .is_attacked(self.board.find(PieceType::King, color)[0], color.opposite())
    }

    /// Returns whether the king is in checkmate
    ///
    /// # Returns
    /// Whether the king is in checkmate
    ///
    /// # Example
    /// ```
    /// use chess_lab::logic::Game;
    ///
    /// let mut game = Game::default();
    ///
    /// game.move_piece("e4").unwrap();
    /// game.move_piece("e5").unwrap();
    /// game.move_piece("Qh5").unwrap();
    /// game.move_piece("Nc6").unwrap();
    /// game.move_piece("Bc4").unwrap();
    /// game.move_piece("Nf6").unwrap();
    /// game.move_piece("Qxf7#").unwrap();
    ///
    /// assert!(game.checkmate());
    /// ```
    ///
    pub fn checkmate(&self) -> bool {
        if self.capture_king {
            let color = if self.is_white_turn {
                Color::White
            } else {
                Color::Black
            };
            let kings = self.board.find(PieceType::King, color);
            return kings.is_empty();
        }
        if !self.check() {
            return false;
        }

        !self.has_legal_moves()
    }

    /// Returns whether the game is in stalemate
    ///
    /// # Returns
    /// Whether the game is in stalemate
    ///
    /// # Example
    /// ```
    /// use chess_lab::logic::Game;
    ///
    /// let game = Game::from_fen("8/8/8/8/8/4KQ2/8/4k3 b - - 0 1").unwrap();
    ///
    /// assert!(game.stalemate());
    /// ```
    ///
    pub fn stalemate(&self) -> bool {
        if self.capture_king {
            return false;
        }
        if self.check() {
            return false;
        }

        !self.has_legal_moves()
    }

    /// Returns whether the game is in insufficient material
    ///
    /// # Returns
    /// Whether the game is in insufficient material
    ///
    /// # Example
    /// ```
    /// use chess_lab::logic::Game;
    ///
    /// let game = Game::from_fen("8/8/8/8/8/4K3/8/4kB2 w - - 0 1").unwrap();
    /// assert!(game.insufficient_material());
    /// ```
    ///
    pub fn insufficient_material(&self) -> bool {
        let white_pieces = self.board.find_all(Color::White);
        let black_pieces = self.board.find_all(Color::Black);

        if white_pieces.len() > 2 || black_pieces.len() > 2 {
            return false;
        }

        let pieces = [white_pieces, black_pieces].concat();
        for sqr in pieces {
            let piece = self.board.get_piece(&sqr).unwrap();
            match piece.piece_type {
                PieceType::Pawn | PieceType::Rook | PieceType::Queen => return false,
                _ => {}
            }
        }

        true
    }

    ///
    ///# Arguments
    ///* `color`: The color of the player that resigned
    ///
    ///# Example
    ///```
    ///use chess_lab::logic::{Game};
    ///use chess_lab::core::{Color, GameStatus, WinReason};
    ///
    ///let mut game = Game::default();
    ///game.resign(Color::White);
    ///
    ///assert_eq!(game.status, GameStatus::BlackWins(WinReason::Resignation));
    ///```
    ///
    pub fn resign(&mut self, color: Color) {
        if self.status != GameStatus::InProgress {
            return;
        }
        self.status = if color == Color::White {
            GameStatus::BlackWins(WinReason::Resignation)
        } else {
            GameStatus::WhiteWins(WinReason::Resignation)
        };
    }

    /// Ends the game and sets the winner to the opposite of the color that lost on time
    ///
    /// # Arguments
    /// * `color`: The color of the player that lost on time
    ///
    /// # Example
    /// ```
    /// use chess_lab::core::{Color, GameStatus, WinReason};
    /// use chess_lab::logic::Game;
    ///
    /// let mut game = Game::default();
    /// game.lost_on_time(Color::White);
    ///
    /// assert_eq!(game.status, GameStatus::BlackWins(WinReason::Time));
    /// ```
    ///
    pub fn lost_on_time(&mut self, color: Color) {
        if self.status != GameStatus::InProgress {
            return;
        }
        self.status = if color == Color::White {
            GameStatus::BlackWins(WinReason::Time)
        } else {
            GameStatus::WhiteWins(WinReason::Time)
        };
    }

    /// Ends the game by a draw due to agreement
    ///
    /// # Example
    /// ```
    /// use chess_lab::core::{GameStatus, DrawReason};
    /// use chess_lab::logic::Game;
    ///
    /// let mut game = Game::default();
    /// game.draw_by_agreement();
    ///
    /// assert_eq!(game.status, GameStatus::Draw(DrawReason::Agreement));
    ///
    pub fn draw_by_agreement(&mut self) {
        if self.status != GameStatus::InProgress {
            return;
        }
        self.status = GameStatus::Draw(DrawReason::Agreement);
    }

    /// Parses a move string
    ///
    /// # Arguments
    /// * `mov`: A move that holds the piece type, start and end square, the move type, the captured piece and the rook start square
    ///
    fn update_rules(&mut self, mut mov: Move) {
        self.is_white_turn = !self.is_white_turn;

        mov.check = self.check();
        mov.checkmate = self.checkmate();

        self.history.add_move(
            mov.clone(),
            MoveInfo::new(
                self.halfmove_clock,
                self.fullmove_number,
                self.en_passant,
                self.castling_rights,
                self.status,
                self.prev_positions.clone(),
            ),
        );

        if matches!(mov.move_type, MoveType::Castle { .. })
            || mov.piece.piece_type == PieceType::King
        {
            self.castling_rights &= match mov.piece.color {
                Color::White => 0b0011,
                Color::Black => 0b1100,
            };
        }
        if mov.piece.piece_type == PieceType::Rook {
            let king = self.board.find(PieceType::King, mov.piece.color)[0];
            match mov.piece.color {
                Color::White => {
                    if mov.from.file < king.file {
                        self.castling_rights &= 0b1011;
                    } else if mov.from.file > king.file {
                        self.castling_rights &= 0b0111;
                    }
                }
                Color::Black => {
                    if mov.from.file < king.file {
                        self.castling_rights &= 0b1110;
                    } else if mov.from.file > king.file {
                        self.castling_rights &= 0b1101;
                    }
                }
            }
        }
        if let Some(PieceType::Rook) = mov.captured_piece {
            let king = self.board.find(PieceType::King, mov.piece.color)[0];
            match mov.piece.color.opposite() {
                Color::White => {
                    if mov.to.file < king.file {
                        self.castling_rights &= 0b1011;
                    } else if mov.to.file > king.file {
                        self.castling_rights &= 0b0111;
                    }
                }
                Color::Black => {
                    if mov.to.file < king.file {
                        self.castling_rights &= 0b1110;
                    } else if mov.to.file > king.file {
                        self.castling_rights &= 0b1101;
                    }
                }
            }
        }
        if matches!(mov.move_type, MoveType::Normal { capture: true, .. })
            || mov.piece.piece_type == PieceType::Pawn
        {
            self.halfmove_clock = 0;
        } else {
            self.halfmove_clock += 1;
        }
        if mov.piece.piece_type == PieceType::Pawn && (&mov.from - &mov.to).1.abs() == 2 {
            let sqrs = self.board.find(PieceType::Pawn, mov.piece.color.opposite());
            let en_passant_sqr = Square {
                file: mov.from.file,
                rank: (mov.from.rank + mov.to.rank) / 2,
            };

            let can_en_passant = sqrs.iter().any(|sqr| {
                let piece = self.board.get_piece(sqr).unwrap();
                piece_movement(&piece, sqr, &en_passant_sqr)
            });

            if can_en_passant {
                self.en_passant = Some(en_passant_sqr);
            } else {
                self.en_passant = None;
            }
        } else {
            self.en_passant = None;
        }
        if self.is_white_turn {
            self.fullmove_number += 1;
        }

        let current_pos = self.get_fen_reduced();
        let posistions = *self.prev_positions.get(&current_pos).unwrap_or(&0);

        self.prev_positions.insert(current_pos, posistions + 1);

        if mov.checkmate {
            self.status = if self.is_white_turn {
                GameStatus::BlackWins(WinReason::Checkmate)
            } else {
                GameStatus::WhiteWins(WinReason::Checkmate)
            };
        } else if self.stalemate() {
            self.status = GameStatus::Draw(DrawReason::Stalemate);
        } else if self.insufficient_material() {
            self.status = GameStatus::Draw(DrawReason::InsufficientMaterial);
        } else if posistions == 2 {
            self.status = GameStatus::Draw(DrawReason::ThreefoldRepetition);
        } else if self.halfmove_clock >= 100 {
            self.status = GameStatus::Draw(DrawReason::FiftyMoveRule);
        } else {
            self.status = GameStatus::InProgress;
        };

        self.history.game_over(self.status);
    }

    /// Finds the squares of the pieces that matches the given criteria to move
    ///
    /// # Arguments
    /// * `piece`: The type of piece to find
    /// * `color`: The color of the piece to find
    /// * `start_sqr`: The criteria for the starting square of the piece to find
    /// * `end_sqr`: The ending square of the piece to find
    /// * `move_type`: The type of move to find
    ///
    /// # Returns
    /// The square of the pieces on the board
    ///
    fn find_pieces(
        &self,
        piece: PieceType,
        color: Color,
        start_sqr: (Option<u8>, Option<u8>),
        end_sqr: &Square,
        move_type: &MoveType,
    ) -> Vec<Square> {
        let mut sqrs = match move_type {
            MoveType::Normal {
                capture: _,
                promotion: _,
            } => self.board.find(piece, color),
            MoveType::EnPassant => self.board.find(PieceType::Pawn, color),
            MoveType::Castle { side: _ } => self.board.find(PieceType::King, color),
        };

        if start_sqr != (None, None) {
            sqrs = sqrs
                .iter()
                .filter(|sqr| -> bool {
                    let has_file = match start_sqr {
                        (Some(file), _) => sqr.file == file,
                        _ => true,
                    };
                    let has_rank = match start_sqr {
                        (_, Some(rank)) => sqr.rank == rank,
                        _ => true,
                    };
                    has_file && has_rank
                })
                .cloned()
                .collect();
        }

        let mut valid_sqrs = Vec::new();
        for sqr in sqrs {
            if self.is_legal(
                &Piece {
                    color,
                    piece_type: piece,
                },
                &sqr,
                end_sqr,
                move_type,
            ) {
                valid_sqrs.push(sqr);
            }
        }

        valid_sqrs
    }

    /// Checks if the move representation has to contain the column or rank of the piece to move
    /// asuming that the move is legal
    ///
    /// # Arguments
    /// * `piece`: The type of piece to move
    /// * `color`: The color of the piece to move
    /// * `start_sqr`: The starting square of the piece to move
    /// * `end_sqr`: The ending square of the piece to move
    /// * `move_type`: The type of move to make
    ///
    /// # Returns
    /// A tuple containing two booleans:
    /// * The first boolean indicates if the column of the piece to move has to be included in the move representation
    /// * The second boolean indicates if the rank of the piece to move has to be included in the move representation
    ///
    fn move_ambiguity(
        &self,
        piece: PieceType,
        color: Color,
        start_sqr: (Option<u8>, Option<u8>),
        end_sqr: &Square,
        move_type: &MoveType,
    ) -> (bool, bool) {
        match start_sqr {
            (None, None) => (false, false),
            (Some(_), None) => {
                let sqrs = self.board.find(piece, color);
                let valid_sqrs = sqrs
                    .iter()
                    .filter(|sqr| {
                        self.is_legal(
                            &Piece {
                                color,
                                piece_type: piece,
                            },
                            sqr,
                            end_sqr,
                            move_type,
                        )
                    })
                    .count();
                (valid_sqrs > 1, false)
            }
            (None, Some(_)) => {
                let sqrs = self.board.find(piece, color);
                let valid_sqrs = sqrs
                    .iter()
                    .filter(|sqr| {
                        self.is_legal(
                            &Piece {
                                color,
                                piece_type: piece,
                            },
                            sqr,
                            end_sqr,
                            move_type,
                        )
                    })
                    .count();
                (false, valid_sqrs > 1)
            }
            (Some(file), Some(rank)) => {
                let sqrs = self.board.find(piece, color);
                let file_ambiguity = sqrs
                    .iter()
                    .filter(|sqr| sqr.rank == rank)
                    .filter(|sqr| {
                        self.is_legal(
                            &Piece {
                                color,
                                piece_type: piece,
                            },
                            sqr,
                            end_sqr,
                            move_type,
                        )
                    })
                    .count()
                    > 1;
                let rank_ambiguity = sqrs
                    .iter()
                    .filter(|sqr| sqr.file == file)
                    .filter(|sqr| {
                        self.is_legal(
                            &Piece {
                                color,
                                piece_type: piece,
                            },
                            sqr,
                            end_sqr,
                            move_type,
                        )
                    })
                    .count()
                    > 1;
                (file_ambiguity, rank_ambiguity)
            }
        }
    }

    /// Checks if castling is legal
    ///
    /// # Arguments
    /// * `piece`: The king piece to castle
    /// * `start_sqr`: The starting square of the king piece
    /// * `end_sqr`: The ending square of the king piece
    /// * `side`: The side to castle
    ///
    /// # Returns
    /// A boolean indicating if the castling is legal
    ///
    fn is_castle_legal(
        &self,
        piece: &Piece,
        start_sqr: &Square,
        end_sqr: &Square,
        side: &CastleType,
    ) -> bool {
        if piece.piece_type != PieceType::King || start_sqr.rank != end_sqr.rank {
            return false;
        }

        match side {
            CastleType::KingSide => {
                if end_sqr.file != 6 {
                    return false;
                }
                if (piece.color == Color::White && self.castling_rights & 0b1000 == 0)
                    || (piece.color == Color::Black && self.castling_rights & 0b0010 == 0)
                {
                    return false;
                }
            }
            CastleType::QueenSide => {
                if end_sqr.file != 2 {
                    return false;
                }
                if (piece.color == Color::White && self.castling_rights & 0b0100 == 0)
                    || (piece.color == Color::Black && self.castling_rights & 0b0001 == 0)
                {
                    return false;
                }
            }
        }
        let file_range = if end_sqr.file < start_sqr.file {
            end_sqr.file..=start_sqr.file
        } else {
            start_sqr.file..=end_sqr.file
        };
        for file in file_range {
            let new_sqr = Square::new(file, start_sqr.rank).unwrap();
            if (&new_sqr != start_sqr && self.board.is_ocupied(&new_sqr))
                || self.board.is_attacked(
                    Square::new(file, start_sqr.rank).unwrap(),
                    piece.color.opposite(),
                )
            {
                return false;
            }
        }
        true
    }

    /// Checks if there are legal moves for the current player
    ///
    /// # Returns
    /// A boolean indicating if there are legal moves for the current player
    ///
    fn has_legal_moves(&self) -> bool {
        let color = if self.is_white_turn {
            Color::White
        } else {
            Color::Black
        };

        for piece_sqr in self.board.find_all(color) {
            let piece = self.board.get_piece(&piece_sqr).unwrap();
            for file in 0..8 {
                for rank in 0..8 {
                    let end_sqr = Square::new(file, rank).unwrap();

                    let mut board = self.board.clone();
                    if !board.can_move(&piece_sqr, &end_sqr).unwrap() {
                        continue;
                    }

                    board.move_piece(&piece_sqr, &end_sqr).unwrap();

                    let king = board.find(PieceType::King, piece.color)[0];
                    if !board.is_attacked(king, piece.color.opposite()) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Gives the FEN string of the position withouth the halfmove clock and fullmove number
    /// to be used as position identifier
    ///
    /// # Returns
    /// The FEN string of the position withouth the halfmove clock and fullmove number
    ///
    fn get_fen_reduced(&self) -> String {
        let fen = self.fen();
        let mut fen_parts: Vec<&str> = fen.split_whitespace().collect();
        fen_parts.pop();
        fen_parts.pop();
        fen_parts.join(" ")
    }
}

impl fmt::Display for Game {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.fen())
    }
}

#[cfg(test)]
mod tests {

    use crate::{
        core::{Color, MoveType, PieceType, Square},
        parsing::square,
    };

    use super::*;

    #[test]
    fn test_fen() {
        let game = Game::default();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
    }

    #[test]
    fn test_fmt() {
        let game = Game::default();
        assert_eq!(
            format!("{}", game),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
    }

    #[test]
    fn test_new_game() {
        let game = Game::new(
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            true,
        )
        .unwrap();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
    }

    #[test]
    fn test_from_fen() {
        let game =
            Game::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
    }

    #[test]
    fn test_move_piece() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1"
        );
    }

    #[test]
    fn test_redundant_move() {
        let mut game = Game::default();
        assert!(game.move_piece("Pe4").is_ok());
        game.move_piece("d5").unwrap();
        assert!(game.move_piece("e4d5").is_ok());
        game.undo();
        game.move_piece("e5").unwrap();
        game.move_piece("f5").unwrap();
        assert!(game.move_piece("Pe5f6").is_ok());
    }

    #[test]
    fn test_invalid_move() {
        let mut game = Game::default();
        assert!(game.move_piece("abc").is_err());
    }

    #[test]
    fn test_castle_kingside() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Nf3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bb5").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("O-O").unwrap();
        assert_eq!(
            game.fen(),
            "r1bqkbnr/1ppp1ppp/p1n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQ1RK1 b kq - 1 4"
        );
    }

    #[test]
    fn test_castle_queenside() {
        let mut game = Game::default();
        game.move_piece("d4").unwrap();
        game.move_piece("d5").unwrap();
        game.move_piece("Nc3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bf4").unwrap();
        game.move_piece("Bf5").unwrap();
        game.move_piece("Qd2").unwrap();
        game.move_piece("Qd7").unwrap();
        game.move_piece("O-O-O").unwrap();
        game.move_piece("O-O-O").unwrap();
        assert_eq!(
            game.fen(),
            "2kr1bnr/pppqpppp/2n5/3p1b2/3P1B2/2N5/PPPQPPPP/2KR1BNR w - - 8 6"
        );
    }

    #[test]
    fn test_castle_through_check() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Nf3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bb5").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("Bxc6").unwrap();
        game.move_piece("dxc6").unwrap();
        game.move_piece("c3").unwrap();
        game.move_piece("Be6").unwrap();
        game.move_piece("d4").unwrap();
        game.move_piece("Bc4").unwrap();
        assert!(game.move_piece("O-O").is_err());

        game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("c5").unwrap();
        game.move_piece("Nf3").unwrap();
        game.move_piece("d6").unwrap();
        game.move_piece("d4").unwrap();
        game.move_piece("cxd4").unwrap();
        game.move_piece("Nxd4").unwrap();
        game.move_piece("Nf6").unwrap();
        game.move_piece("Nc3").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("Be3").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Nb3").unwrap();
        game.move_piece("Bg4").unwrap();
        game.move_piece("Qd2").unwrap();
        game.move_piece("Be7").unwrap();
        println!("{}", game);
        assert!(game.move_piece("O-O-O").is_err());
    }

    #[test]
    fn test_castle_with_no_rights() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Nf3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bb5").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("Ke2").unwrap();
        game.move_piece("Nf6").unwrap();
        game.move_piece("Ke1").unwrap();
        game.move_piece("d6").unwrap();
        assert!(game.move_piece("O-O").is_err());

        game = Game::default();
        game.move_piece("d4").unwrap();
        game.move_piece("d5").unwrap();
        game.move_piece("Nc3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bf4").unwrap();
        game.move_piece("Bf5").unwrap();
        game.move_piece("Qd2").unwrap();
        game.move_piece("Qd7").unwrap();
        game.move_piece("Kd1").unwrap();
        game.move_piece("Kd8").unwrap();
        game.move_piece("Ke1").unwrap();
        game.move_piece("Ke8").unwrap();
        assert!(game.move_piece("O-O-O").is_err());
    }

    #[test]
    fn test_is_castle_legal_no_rights_kingside() {
        let game = Game {
            castling_rights: 0,
            ..Default::default()
        };
        let white_king = Piece::new(Color::White, PieceType::King);
        let black_king = Piece::new(Color::Black, PieceType::King);

        let white_start = square!("e1");
        let black_start = square!("e8");

        let white_end = square!("g1");
        let black_end = square!("g8");

        assert!(!game.is_castle_legal(
            &white_king,
            &white_start,
            &white_end,
            &CastleType::KingSide
        ));
        assert!(!game.is_castle_legal(
            &black_king,
            &black_start,
            &black_end,
            &CastleType::KingSide
        ));
    }

    #[test]
    fn test_is_castle_legal_no_rights_queenside() {
        let game = Game {
            castling_rights: 0,
            ..Default::default()
        };
        let white_king = Piece::new(Color::White, PieceType::King);
        let black_king = Piece::new(Color::Black, PieceType::King);

        let white_start = square!("e1");
        let black_start = square!("e8");

        let white_end = square!("c1");
        let black_end = square!("c8");

        assert!(!game.is_castle_legal(
            &white_king,
            &white_start,
            &white_end,
            &CastleType::QueenSide
        ));
        assert!(!game.is_castle_legal(
            &black_king,
            &black_start,
            &black_end,
            &CastleType::QueenSide
        ));
    }

    #[test]
    fn test_is_legal_invalid_promotion() {
        let game = Game::default();

        assert!(!game.is_legal(
            &Piece::new(Color::White, PieceType::Pawn),
            &square!("e2"),
            &square!("e4"),
            &MoveType::Normal {
                capture: false,
                promotion: Some(PieceType::Queen)
            },
        ));
    }

    #[test]
    fn test_is_legal_nonsense_move() {
        let game = Game::default();
        assert!(!game.is_legal(
            &Piece::new(Color::White, PieceType::Knight),
            &square!("e1"),
            &square!("e1"),
            &MoveType::Castle {
                side: CastleType::KingSide,
            },
        ))
    }

    #[test]
    fn test_en_passant() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("d5").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("f5").unwrap();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3"
        );
        game.move_piece("exf6").unwrap();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/ppp1p1pp/5P2/3p4/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 3"
        );
    }

    #[test]
    fn test_castle_rights() {
        let mut game = Game::default();
        game.move_piece("a3").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("Ra2").unwrap();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/1ppppppp/p7/8/8/P7/RPPPPPPP/1NBQKBNR b Kkq - 1 2"
        );
        game.move_piece("Ra7").unwrap();
        assert_eq!(
            game.fen(),
            "1nbqkbnr/rppppppp/p7/8/8/P7/RPPPPPPP/1NBQKBNR w Kk - 2 3"
        );

        game.move_piece("h3").unwrap();
        game.move_piece("h6").unwrap();
        game.move_piece("Rh2").unwrap();
        assert_eq!(
            game.fen(),
            "1nbqkbnr/rpppppp1/p6p/8/8/P6P/RPPPPPPR/1NBQKBN1 b k - 1 4"
        );
        game.move_piece("Rh7").unwrap();
        assert_eq!(
            game.fen(),
            "1nbqkbn1/rppppppr/p6p/8/8/P6P/RPPPPPPR/1NBQKBN1 w - - 2 5"
        );
    }

    #[test]
    fn test_promotion() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("d5").unwrap();
        game.move_piece("exd5").unwrap();
        game.move_piece("c6").unwrap();
        game.move_piece("dxc6").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("cxb7").unwrap();
        game.move_piece("a5").unwrap();
        game.move_piece("bxa8=Q").unwrap();
        assert_eq!(
            game.fen(),
            "Qnbqkbnr/4pppp/8/p7/8/8/PPPP1PPP/RNBQKBNR b KQk - 0 5"
        );
    }

    #[test]
    fn test_promotion_invalid() {
        let mut game = Game::default();
        assert!(game.move_piece("e4=Q").is_err());
        assert!(game.move_piece("Ke4=Q").is_err());
    }

    #[test]
    fn test_illegal_move() {
        let mut game = Game::default();
        assert!(game.move_piece("e5").is_err());
        game.move_piece("e4").unwrap();
        assert!(game.move_piece("e4").is_err());
        game.move_piece("e5").unwrap();
        assert!(game.move_piece("Nf6").is_err());
        assert!(game.move_piece("d4=Q").is_err());
    }

    #[test]
    fn test_get_piece_at() {
        let game = Game::default();
        let piece = game.get_piece_at(square!("e2")).unwrap();
        assert_eq!(piece.piece_type, PieceType::Pawn);
        assert_eq!(piece.color, Color::White);

        assert!(game.get_piece_at(square!("e4")).is_none());
    }

    #[test]
    fn test_get_legal_moves() {
        let mut game = Game::default();
        let legal_moves = game.get_legal_moves(square!("e2"));

        assert_eq!(legal_moves.len(), 2);
        assert!(legal_moves.iter().any(|m| m.to == square!("e3")));
        assert!(legal_moves.iter().any(|m| m.to == square!("e4")));

        let legal_moves = game.get_legal_moves(square!("e1"));
        assert_eq!(legal_moves.len(), 0);

        game.move_piece("e4").unwrap();

        let legal_moves = game.get_legal_moves(square!("e7"));

        assert_eq!(legal_moves.len(), 2);
        assert!(legal_moves.iter().any(|m| m.to == square!("e6")));
        assert!(legal_moves.iter().any(|m| m.to == square!("e5")));
    }

    #[test]
    fn test_get_legal_moves_no_piece() {
        let game = Game::default();
        let legal_moves = game.get_legal_moves(square!("e4"));
        assert_eq!(legal_moves.len(), 0);
    }

    #[test]
    fn test_get_legal_moves_oposite_color() {
        let game = Game::default();
        let legal_moves = game.get_legal_moves(square!("e7"));
        assert_eq!(legal_moves.len(), 0);
    }

    #[test]
    fn test_get_legal_moves_castle() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Nf3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bb5").unwrap();
        game.move_piece("a6").unwrap();

        let legal_moves = game.get_legal_moves(square!("e1"));
        assert_eq!(legal_moves.len(), 3);
        assert!(legal_moves.iter().any(|mov| matches!(
            mov.move_type,
            MoveType::Castle {
                side: CastleType::KingSide
            }
        )));
        assert!(legal_moves
            .iter()
            .any(|mov| matches!(mov.rook_from, Some(Square { file: 7, rank: 0 }))));

        let mut game = Game::default();
        game.move_piece("d4").unwrap();
        game.move_piece("d5").unwrap();
        game.move_piece("Nc3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bf4").unwrap();
        game.move_piece("Bf5").unwrap();
        game.move_piece("Qd2").unwrap();
        game.move_piece("Qd7").unwrap();

        let legal_moves = game.get_legal_moves(square!("e1"));
        assert_eq!(legal_moves.len(), 2);
        assert!(legal_moves.iter().any(|mov| matches!(
            mov.move_type,
            MoveType::Castle {
                side: CastleType::QueenSide
            }
        )));
        assert!(legal_moves
            .iter()
            .any(|mov| matches!(mov.rook_from, Some(Square { file: 0, rank: 0 }))));
    }

    #[test]
    fn test_get_legal_moves_en_passant() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("d5").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("f5").unwrap();

        let legal_moves = game.get_legal_moves(square!("e5"));
        assert_eq!(legal_moves.len(), 2);
        assert!(legal_moves.iter().any(|m| m.to == square!("e6")));
        assert!(legal_moves.iter().any(|m| m.to == square!("f6")));
    }

    #[test]
    fn test_get_legal_moves_promotion() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("d5").unwrap();
        game.move_piece("exd5").unwrap();
        game.move_piece("c6").unwrap();
        game.move_piece("dxc6").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("cxb7").unwrap();
        game.move_piece("a5").unwrap();

        let legal_moves = game.get_legal_moves(square!("b7"));
        assert_eq!(legal_moves.len(), 2);
        assert_eq!(
            legal_moves.iter().map(|v| v.to).collect::<Vec<Square>>(),
            vec![square!("a8"), square!("c8")]
        );
        assert!(matches!(
            legal_moves[0].move_type,
            MoveType::Normal {
                capture: true,
                promotion: Some(PieceType::Queen) // Asume that the promotion is always to queen for simplicity
            }
        ));
    }

    #[test]
    fn test_ambiguity() {
        let mut game = Game::default();
        game.move_piece("Nf3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Na3").unwrap();
        game.move_piece("Nb8").unwrap();
        game.move_piece("Nc4").unwrap();
        game.move_piece("Nc6").unwrap();

        assert!(game.move_piece("Ne5").is_err());
    }

    #[test]
    fn test_undo() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.undo();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
    }

    #[test]
    fn test_undo_no_moves() {
        let mut game = Game::default();
        game.undo();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
    }

    #[test]
    fn test_undo_castle_kingside() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Nf3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bb5").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("O-O").unwrap();
        game.undo();
        assert_eq!(
            game.fen(),
            "r1bqkbnr/1ppp1ppp/p1n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 0 4"
        );
    }

    #[test]
    fn test_undo_castle_queenside() {
        let mut game = Game::default();
        game.move_piece("d4").unwrap();
        game.move_piece("d5").unwrap();
        game.move_piece("Nc3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bf4").unwrap();
        game.move_piece("Bf5").unwrap();
        game.move_piece("Qd2").unwrap();
        game.move_piece("Qd7").unwrap();
        game.move_piece("O-O-O").unwrap();
        game.undo();
        assert_eq!(
            game.fen(),
            "r3kbnr/pppqpppp/2n5/3p1b2/3P1B2/2N5/PPPQPPPP/R3KBNR w KQkq - 6 5"
        );
    }

    #[test]
    fn test_undo_en_passant() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("d5").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("f5").unwrap();
        game.move_piece("exf6").unwrap();
        game.undo();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3"
        );
    }

    #[test]
    fn test_undo_promotion() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("d5").unwrap();
        game.move_piece("exd5").unwrap();
        game.move_piece("c6").unwrap();
        game.move_piece("dxc6").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("cxb7").unwrap();
        game.move_piece("a5").unwrap();
        game.move_piece("bxa8=Q").unwrap();
        game.undo();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/1P2pppp/8/p7/8/8/PPPP1PPP/RNBQKBNR w KQkq - 0 5"
        );
    }

    #[test]
    fn test_undo_castle_rights() {
        let mut game = Game::default();
        game.move_piece("a3").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("Ra2").unwrap();
        game.move_piece("Ra7").unwrap();
        game.move_piece("h3").unwrap();
        game.move_piece("h6").unwrap();
        game.move_piece("Rh2").unwrap();
        game.move_piece("Rh7").unwrap();
        game.undo();
        assert_eq!(
            game.fen(),
            "1nbqkbnr/rpppppp1/p6p/8/8/P6P/RPPPPPPR/1NBQKBN1 b k - 1 4"
        );
    }

    #[test]
    fn test_redo() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.undo();
        game.redo();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1"
        );
        game.undo();
    }

    #[test]
    fn test_redo_no_moves() {
        let mut game = Game::default();
        game.redo();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
    }

    #[test]
    fn test_redo_castle() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Nf3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bb5").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("O-O").unwrap();
        game.undo();
        game.redo();
        assert_eq!(
            game.fen(),
            "r1bqkbnr/1ppp1ppp/p1n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQ1RK1 b kq - 1 4"
        );
    }

    #[test]
    fn test_redo_en_passant() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("d5").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("f5").unwrap();
        game.move_piece("exf6").unwrap();
        game.undo();
        game.redo();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/ppp1p1pp/5P2/3p4/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 3"
        );
    }

    #[test]
    fn test_redo_promotion() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("d5").unwrap();
        game.move_piece("exd5").unwrap();
        game.move_piece("c6").unwrap();
        game.move_piece("dxc6").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("cxb7").unwrap();
        game.move_piece("a5").unwrap();
        game.move_piece("bxa8=Q").unwrap();
        game.undo();
        game.redo();
        assert_eq!(
            game.fen(),
            "Qnbqkbnr/4pppp/8/p7/8/8/PPPP1PPP/RNBQKBNR b KQk - 0 5"
        );
    }

    #[test]
    fn test_redo_castle_rights() {
        let mut game = Game::default();
        game.move_piece("a3").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("Ra2").unwrap();
        game.move_piece("Ra7").unwrap();
        game.move_piece("h3").unwrap();
        game.move_piece("h6").unwrap();
        game.move_piece("Rh2").unwrap();
        game.move_piece("Rh7").unwrap();
        game.undo();
        game.redo();
        assert_eq!(
            game.fen(),
            "1nbqkbn1/rppppppr/p6p/8/8/P6P/RPPPPPPR/1NBQKBN1 w - - 2 5"
        );
    }

    #[test]
    fn test_redo_principal_line() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.undo();
        game.move_piece("d4").unwrap();
        game.undo();

        assert_eq!(game.history.all_next_moves().len(), 2);

        game.redo();
        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1"
        );
    }

    #[test]
    fn test_multiple_redos() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Nf3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bb5").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("O-O").unwrap();

        game.start();

        game.redo();
        game.redo();
        game.redo();
        game.redo();
        game.redo();
        game.redo();
        game.redo();

        assert_eq!(
            game.fen(),
            "r1bqkbnr/1ppp1ppp/p1n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQ1RK1 b kq - 1 4"
        );
    }

    #[test]
    fn test_auto_redo() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.undo();
        game.undo();
        game.move_piece("e4").unwrap();
        game.redo();

        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2"
        );
    }

    #[test]
    fn test_play_other_move() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.undo();
        game.move_piece("d4").unwrap();

        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1"
        );

        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Nf3").unwrap();
        game.undo();
        game.move_piece("Nc3").unwrap();

        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppp1ppp/8/4p3/4P3/2N5/PPPP1PPP/R1BQKBNR b KQkq - 1 2"
        );
    }

    #[test]
    fn test_redo_nth() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.undo();
        game.move_piece("d4").unwrap();
        game.undo();
        game.redo_nth(1);
        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1"
        );
    }

    #[test]
    fn test_redo_nth_no_moves() {
        let mut game = Game::default();
        game.redo_nth(0);
        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
    }

    #[test]
    fn test_start() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Nf3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bb5").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("O-O").unwrap();

        game.start();

        assert_eq!(
            game.fen(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
    }

    #[test]
    fn test_end() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Nf3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bb5").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("O-O").unwrap();

        game.start();
        game.end();

        assert_eq!(
            game.fen(),
            "r1bqkbnr/1ppp1ppp/p1n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQ1RK1 b kq - 1 4"
        );
    }

    #[test]
    fn test_pgn() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Nf3").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bb5").unwrap();
        game.move_piece("a6").unwrap();
        game.move_piece("Ba4").unwrap();
        game.move_piece("Nf6").unwrap();
        game.move_piece("O-O").unwrap();
        game.move_piece("Be7").unwrap();
        game.move_piece("Re1").unwrap();
        game.move_piece("b5").unwrap();
        game.move_piece("Bb3").unwrap();
        game.move_piece("O-O").unwrap();
        game.move_piece("c3").unwrap();
        game.move_piece("d5").unwrap();
        game.undo();
        game.undo();
        game.undo();
        game.undo();
        game.undo();
        game.move_piece("O-O").unwrap();
        game.move_piece("c3").unwrap();
        game.move_piece("b5").unwrap();
        game.move_piece("Bc2").unwrap();

        let pgn = game.pgn();
        assert!(
            pgn.contains(
                "1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5 (6... O-O 7. c3 b5 8. Bc2) 7. Bb3 O-O 8. c3 d5"
            )
        );
    }

    #[test]
    fn test_get_castle_rook_sqr() {
        let mut game = Game::default();
        assert_eq!(
            game.get_castle_rook_sqr(CastleType::KingSide),
            Some(square!("h1"))
        );
        assert_eq!(
            game.get_castle_rook_sqr(CastleType::QueenSide),
            Some(square!("a1"))
        );

        game.move_piece("e4").unwrap();

        assert_eq!(
            game.get_castle_rook_sqr(CastleType::KingSide),
            Some(square!("h8"))
        );
        assert_eq!(
            game.get_castle_rook_sqr(CastleType::QueenSide),
            Some(square!("a8"))
        );
    }

    #[test]
    fn test_get_castle_rook_sqr_after_castle() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Nf3").unwrap();
        game.move_piece("Nf6").unwrap();
        game.move_piece("Bb5").unwrap();
        game.move_piece("Bb4").unwrap();
        game.move_piece("O-O").unwrap();

        assert_eq!(
            game.get_castle_rook_sqr(CastleType::KingSide),
            Some(square!("h8"))
        );
        assert_eq!(
            game.get_castle_rook_sqr(CastleType::QueenSide),
            Some(square!("a8"))
        );

        game.move_piece("O-O").unwrap();

        assert_eq!(game.get_castle_rook_sqr(CastleType::KingSide), None);
        assert_eq!(game.get_castle_rook_sqr(CastleType::QueenSide), None);

        game.move_piece("a3").unwrap();

        assert_eq!(game.get_castle_rook_sqr(CastleType::KingSide), None);
        assert_eq!(game.get_castle_rook_sqr(CastleType::QueenSide), None);
    }

    #[test]
    fn test_check() {
        let mut game = Game::default();
        game.move_piece("c4").unwrap();
        game.move_piece("d6").unwrap();
        game.move_piece("Qa4+").unwrap();
        assert!(game.check());
    }

    #[test]
    fn test_check_pgn() {
        let mut game = Game::default();
        game.move_piece("c4").unwrap();
        game.move_piece("d6").unwrap();
        game.move_piece("Qa4+").unwrap();
        assert!(game.pgn().contains("1. c4 d6 2. Qa4+"));
    }

    #[test]
    fn test_checkmate() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Qh5").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bc4").unwrap();
        game.move_piece("Nf6").unwrap();
        game.move_piece("Qxf7#").unwrap();
        assert_eq!(game.status, GameStatus::WhiteWins(WinReason::Checkmate));
        assert!(game.checkmate());

        game = Game::default();
        game.move_piece("f3").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("g4").unwrap();
        game.move_piece("Qh4#").unwrap();
        assert_eq!(game.status, GameStatus::BlackWins(WinReason::Checkmate));
        assert!(game.checkmate());
    }

    #[test]
    fn test_stalemate_pgn() {
        let mut game = Game::from_fen("6k1/8/6K1/5Q2/8/8/8/8 w - - 0 1").unwrap();
        game.move_piece("Qf6").unwrap();
        println!("{}", game.pgn());
        assert!(game.pgn().contains("[Result \"1/2-1/2\"]"));
        assert!(game.pgn().contains("1. Qf6 1/2-1/2"));
    }

    #[test]
    fn test_checkmate_pgn() {
        let mut game = Game::default();
        game.move_piece("e4").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("Qh5").unwrap();
        game.move_piece("Nc6").unwrap();
        game.move_piece("Bc4").unwrap();
        game.move_piece("Nf6").unwrap();
        game.move_piece("Qxf7#").unwrap();
        assert!(game
            .pgn()
            .contains("[Result \"1-0\"]\n1. e4 e5 2. Qh5 Nc6 3. Bc4 Nf6 4. Qxf7# 1-0\n"));
    }

    #[test]
    fn test_fifty_move_rule() {
        let mut game = Game::from_fen("8/4P3/8/8/8/4K3/8/4k3 w - - 99 50").unwrap();
        game.move_piece("Kd3").unwrap();
        assert_eq!(game.status, GameStatus::Draw(DrawReason::FiftyMoveRule));
    }

    #[test]
    fn test_stalemate() {
        let mut game = Game::from_fen("8/8/8/8/4Q3/4K3/8/4k3 w - - 0 1").unwrap();
        game.move_piece("Qd3").unwrap();
        assert!(game.stalemate());
        assert_eq!(game.status, GameStatus::Draw(DrawReason::Stalemate));
    }

    #[test]
    fn test_insufficient_material() {
        let mut game = Game::from_fen("8/8/8/8/8/3pK3/8/4kB2 w - - 0 1").unwrap();
        game.move_piece("Bxd3").unwrap();
        assert!(game.insufficient_material());
        assert_eq!(
            game.status,
            GameStatus::Draw(DrawReason::InsufficientMaterial)
        );
    }

    #[test]
    fn test_resign() {
        let mut game = Game::default();
        game.resign(Color::White);
        assert_eq!(game.status, GameStatus::BlackWins(WinReason::Resignation));

        game = Game::default();
        game.resign(Color::Black);
        assert_eq!(game.status, GameStatus::WhiteWins(WinReason::Resignation));
        game.resign(Color::White);
        // this should have no effect
        assert_eq!(game.status, GameStatus::WhiteWins(WinReason::Resignation));
    }

    #[test]
    fn test_lose_on_time() {
        let mut game = Game::default();
        game.lost_on_time(Color::White);
        assert_eq!(game.status, GameStatus::BlackWins(WinReason::Time));

        game = Game::default();
        game.lost_on_time(Color::Black);
        assert_eq!(game.status, GameStatus::WhiteWins(WinReason::Time));
        game.lost_on_time(Color::White);
        // this should have no effect
        assert_eq!(game.status, GameStatus::WhiteWins(WinReason::Time));
    }

    #[test]
    fn test_draw_by_agreement() {
        let mut game = Game::default();
        game.draw_by_agreement();
        assert_eq!(game.status, GameStatus::Draw(DrawReason::Agreement));

        game = Game::default();
        game.resign(Color::White);
        // drawing a ended game should have no effect
        game.draw_by_agreement();
        assert_eq!(game.status, GameStatus::BlackWins(WinReason::Resignation));
    }

    #[test]
    fn test_move_ambiguity() {
        let game =
            Game::from_fen("r3k1nr/ppq2ppp/2nbp3/3p3b/3P4/2PB1N1P/PP3PP1/RNBQR1K1 w kq - 3 10")
                .unwrap();
        assert_eq!(
            game.move_ambiguity(
                PieceType::Knight,
                Color::White,
                (Some(1), None),
                &square!("d2"),
                &MoveType::Normal {
                    capture: false,
                    promotion: None
                }
            ),
            (true, false)
        );
    }

    #[test]
    fn test_capture_king_game() {
        let mut game = Game::new(
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            true,
        )
        .unwrap();

        game.move_piece("f3").unwrap();
        game.move_piece("e5").unwrap();
        game.move_piece("g4").unwrap();
        game.move_piece("Qh4").unwrap();
        assert!(!game.checkmate());
        game.move_piece("Kf2").unwrap();
        game.move_piece("Qxf2").unwrap();
        assert!(game.checkmate());
    }
}
