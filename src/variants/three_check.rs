use chess_lab_parsing::parse_three_check_field;

use crate::{
    core::{Color, GameStatus, Move, Piece, Square, Variant, VariantBuilder, WinReason},
    errors::{FenError, MoveError, PGNError},
    logic::Game,
    parsing::{
        fen::get_minified_fen,
        pgn::{parse_multiple_pgn, parse_pgn},
    },
    utils::os::{read_file, write_file},
};

/// Three Check Chess [Variant]
/// In Three Check Chess, the objective is to check the opponent's king three times.
/// The first player to deliver three checks wins the game, regardless of the Square on the board.
/// This variant adds an extra layer of strategy, as players must balance between attacking and defending against checks.
///
/// # Attributes
/// * `game` - The game struct that holds the state of the game
///
pub struct ThreeCheckChess {
    pub game: Game,
    pub checks: (u8, u8),
}

impl Default for ThreeCheckChess {
    /// Creates a new instance of the [ThreeCheckChess] [Variant] with default values
    ///
    /// # Returns
    /// A new instance of the [ThreeCheckChess] [Variant]
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let game = ThreeCheckChess::default();
    /// ```
    ///
    fn default() -> Self {
        Self {
            game: Game::default(),
            checks: (3, 3),
        }
    }
}

impl VariantBuilder for ThreeCheckChess {
    /// Returns the name of the variant
    ///
    /// # Returns
    /// The name of the variant as a string slice
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::VariantBuilder;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let name = ThreeCheckChess::name();
    /// assert_eq!(name, "Three-check");
    /// ```
    ///
    fn name() -> &'static str {
        "Three-check"
    }

    /// Creates a new instance of the [ThreeCheckChess] [Variant] with the given game state
    ///
    /// # Arguments
    /// * `game` - The game struct that holds the state of the game
    ///
    /// # Returns
    /// A new instance of the [ThreeCheckChess] [Variant]
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::VariantBuilder;
    /// # use chess_lab::logic::Game;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let game = Game::default();
    /// let three_check_game = ThreeCheckChess::new(game);
    /// ```
    ///
    fn new(game: Game) -> Self {
        let mut game = game;
        let mut checks = (3, 3);
        let parts = game.starting_fen.split_whitespace().collect::<Vec<_>>();

        if parts.len() == 7 {
            if let Ok(parsed) = parse_three_check_field(parts[4]) {
                checks = parsed;
            }
        } else if parts.len() == 6 {
            game.starting_fen = format!(
                "{} {} {} {} 3+3 {} {}",
                parts[0], parts[1], parts[2], parts[3], parts[4], parts[5]
            );
        }

        Self { game, checks }
    }

    /// Creates a new instance of the [ThreeCheckChess] [Variant] from a FEN string
    ///
    /// # Arguments
    /// * `fen` - A string slice that holds the FEN representation of the game
    ///
    /// # Returns
    /// A new instance of the [ThreeCheckChess] [Variant] if the FEN string is valid, otherwise returns a [FenError]
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::VariantBuilder;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    /// use chess_lab::parsing::fen;
    /// let game: ThreeCheckChess = fen!("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    /// ```
    ///
    fn from_fen(fen: &str) -> Result<Self, FenError> {
        let parts = fen.split_whitespace().collect::<Vec<_>>();
        let checks = match parts.len() {
            6 => (3, 3),
            7 => parse_three_check_field(parts[4]).map_err(|_| FenError::new(fen.to_string()))?,
            _ => return Err(FenError::new(fen.to_string())),
        };

        // In extended Three-Check FEN, remove the check field before parsing
        // the standard six fields through Game::from_fen.
        let standard_fen = if parts.len() == 7 {
            format!(
                "{} {} {} {} {} {}",
                parts[0], parts[1], parts[2], parts[3], parts[5], parts[6]
            )
        } else {
            fen.to_string()
        };

        let mut variant = Self::new(Game::from_fen(&standard_fen)?);
        variant.checks = checks;
        Ok(variant)
    }

    /// Creates a new instance of the [ThreeCheckChess] [Variant] from a PGN string
    ///
    /// # Arguments
    /// * `pgn` - A string slice that holds the PGN representation of the game
    ///
    /// # Returns
    /// A new instance of the [ThreeCheckChess] [Variant] if the PGN string is valid, otherwise returns a [PGNError]
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::parsing::pgn;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let game: ThreeCheckChess =
    ///     pgn!("[Event \"Three-check\"]\n[Variant \"Three-check\"]\n\n1. e4 e5 2. Nf3 Nc6 3. Bb5 a6");
    /// ```
    ///
    fn from_pgn(pgn: &str) -> Result<Self, PGNError> {
        parse_pgn(pgn)
    }

    /// Loads a game from a PGN file
    ///
    /// # Arguments
    /// * `path` - A string slice that holds the path to the PGN file
    ///
    /// # Returns
    /// A new instance of the [ThreeCheckChess] [Variant] if the PGN
    /// file is valid, otherwise returns a [PGNError]
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::VariantBuilder;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let path = "data/three_check/ex1.pgn";
    /// let game = ThreeCheckChess::load(path).unwrap();
    /// ```
    ///
    fn load(path: &str) -> Result<Self, PGNError> {
        let pgn = read_file(path)?;
        Self::from_pgn(&pgn)
    }

    /// Loads multiple games from a PGN file
    ///
    /// # Arguments
    /// * `path` - A string slice that holds the path to the PGN file
    ///
    /// # Returns
    /// A vector of [ThreeCheckChess] games if the PGN file is valid,
    /// otherwise returns a [PGNError]
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::VariantBuilder;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let path = "data/three_check/ex2.pgn";
    /// let games = ThreeCheckChess::load_all(path).unwrap();
    /// ```
    ///
    fn load_all(path: &str) -> Result<Vec<Self>, PGNError> {
        let pgn = read_file(path)?;
        parse_multiple_pgn(&pgn)
    }
}

impl Variant for ThreeCheckChess {
    /// Moves a [Piece] on the board and tracks checks
    ///
    /// # Arguments
    /// * `move_str` - A move string in algebraic notation
    ///
    /// # Returns
    /// A `Result<GameStatus, MoveError>` object
    /// * `Ok(GameStatus)` - The status of the game after the move
    /// * `Err(MoveError)` - An error occurred while moving the piece
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::{GameStatus, Variant};
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let mut game = ThreeCheckChess::default();
    /// let status = game.move_piece("e4");
    ///
    /// assert_eq!(status, Ok(GameStatus::InProgress));
    /// ```
    ///
    fn move_piece(&mut self, move_str: &str) -> Result<GameStatus, MoveError> {
        let moving_white = self.game.is_white_turn;
        let status = self.game.move_piece(move_str)?;
        if let GameStatus::InProgress = status {
            if self.game.check() {
                if moving_white {
                    self.checks.0 = self.checks.0.saturating_sub(1);
                    if self.checks.0 == 0 {
                        return Ok(GameStatus::WhiteWins(WinReason::Checkmate));
                    }
                } else {
                    self.checks.1 = self.checks.1.saturating_sub(1);
                    if self.checks.1 == 0 {
                        return Ok(GameStatus::BlackWins(WinReason::Checkmate));
                    }
                }
            }
        }
        Ok(status)
    }

    /// Undoes the last [Move] and rolls back check counters
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let mut game = ThreeCheckChess::default();
    /// game.move_piece("e4").unwrap();
    /// game.undo();
    ///
    /// assert_eq!(game.fen(), "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 3+3 0 1");
    /// ```
    ///
    fn undo(&mut self) {
        let was_checked = self.game.check();
        let mover_was_white = !self.game.is_white_turn;
        self.game.undo();
        if was_checked {
            if mover_was_white {
                self.checks.0 = self.checks.0.saturating_add(1).min(3);
            } else {
                self.checks.1 = self.checks.1.saturating_add(1).min(3);
            }
        }
    }

    /// Redoes the last undone [Move] and reapplies check counters
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let mut game = ThreeCheckChess::default();
    /// game.move_piece("e4").unwrap();
    /// game.undo();
    /// game.redo();
    ///
    /// assert_eq!(game.fen(), "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 3+3 0 1");
    /// ```
    ///
    fn redo(&mut self) {
        let mover_will_be_white = self.game.is_white_turn;
        self.game.redo();
        if self.game.check() {
            if mover_will_be_white {
                self.checks.0 = self.checks.0.saturating_sub(1);
            } else {
                self.checks.1 = self.checks.1.saturating_sub(1);
            }
        }
    }

    /// Returns the PGN string of the game
    ///
    /// # Returns
    /// The PGN string of the game
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let mut game = ThreeCheckChess::default();
    /// game.move_piece("e4").unwrap();
    /// game.move_piece("e5").unwrap();
    /// let pgn = game.pgn();
    ///
    /// assert!(pgn.contains("1. e4 e5"));
    /// ```
    ///
    fn pgn(&self) -> String {
        self.game.pgn()
    }

    /// Returns the FEN string of the game
    ///
    /// # Returns
    /// The FEN string of the game
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let game = ThreeCheckChess::default();
    /// let fen = game.fen();
    ///
    /// assert_eq!(fen, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 3+3 0 1");
    /// ```
    ///
    fn fen(&self) -> String {
        let game_fen = self.game.fen();
        let parts = game_fen.split_whitespace().collect::<Vec<_>>();
        if parts.len() == 6 {
            format!(
                "{} {} {} {} {}+{} {} {}",
                parts[0],
                parts[1],
                parts[2],
                parts[3],
                self.checks.0,
                self.checks.1,
                parts[4],
                parts[5]
            )
        } else {
            self.game.fen()
        }
    }

    /// Returns the piece at a given Square
    ///
    /// # Arguments
    /// * `sqr` - The Square to get the piece from
    ///
    /// # Returns
    /// The piece at the given Square, if there is one
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// use chess_lab::parsing::square;
    ///
    /// let game = ThreeCheckChess::default();
    /// let piece = game.get_piece_at(square!("e2"));
    /// assert!(piece.is_some());
    /// assert_eq!(piece.unwrap().to_string(), "P");
    /// ```
    ///
    fn get_piece_at(&self, sqr: Square) -> Option<Piece> {
        self.game.get_piece_at(sqr)
    }

    /// Returns the legal moves of a piece at a given Square
    ///
    /// # Arguments
    /// * `sqr` - The Square to get the legal moves for
    ///
    /// # Returns
    /// A vector of legal moves for the piece at the given Square
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// use chess_lab::parsing::square;
    ///
    /// let game = ThreeCheckChess::default();
    /// let legal_moves = game.get_legal_moves(square!("e2"));
    /// assert!(legal_moves.iter().any(|m| m.to_string() == "e4"));
    /// ```
    ///
    fn get_legal_moves(&self, sqr: Square) -> Vec<Move> {
        self.game.get_legal_moves(sqr)
    }

    /// Saves the game to a file
    ///
    /// # Arguments
    /// * `path` - The path to the file
    /// * `overwrite` - Whether to overwrite the file if it already exists
    ///
    /// # Returns
    /// A `Result<(), std::io::Error>` object
    /// * `Ok(())` - The game was saved successfully
    /// * `Err(std::io::Error)` - An error occurred while saving the game
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let game = ThreeCheckChess::default();
    /// let path = "data/standard/ex.pgn";
    ///
    /// game.save(path, true).unwrap();
    /// ```
    ///
    fn save(&self, path: &str, overwrite: bool) -> Result<(), std::io::Error> {
        write_file(path, self.pgn().as_str(), !overwrite)?;
        Ok(())
    }

    /// Resigns the game for a player
    ///
    /// # Arguments
    /// * `color` - The [Color] of the player who resigns
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// use chess_lab::core::Color;
    /// let mut game = ThreeCheckChess::default();
    /// game.resign(Color::White);
    /// ```
    ///
    fn resign(&mut self, color: Color) {
        self.game.resign(color)
    }

    /// Sets the game as a draw by agreement
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let mut game = ThreeCheckChess::default();
    /// game.draw();
    /// ```
    ///
    fn draw(&mut self) {
        self.game.draw_by_agreement()
    }

    /// Sets the game as lost on time for a player
    ///
    /// # Arguments
    /// * `color` - The [Color] of the player who lost on time
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// use chess_lab::core::Color;
    /// let mut game = ThreeCheckChess::default();
    /// game.lost_on_time(Color::Black);
    /// ```
    ///
    fn lost_on_time(&mut self, color: Color) {
        self.game.lost_on_time(color)
    }

    /// Returns the minified FEN string of the game
    ///
    /// # Returns
    /// The minified FEN string of the game
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let game = ThreeCheckChess::default();
    /// let minified_fen = game.get_minified_fen();
    /// assert_eq!(minified_fen, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR");
    /// ```
    ///
    fn get_minified_fen(&self) -> String {
        get_minified_fen(&self.fen())
    }

    /// Returns the last [Move] of the game
    ///
    /// # Returns
    /// The last [Move] of the game, if there is one
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let mut game = ThreeCheckChess::default();
    /// game.move_piece("e4").unwrap();
    /// let last_move = game.get_last_move();
    /// assert_eq!(last_move.unwrap().to_string(), "e4");
    /// ```
    ///
    fn get_last_move(&self) -> Option<Move> {
        self.game.get_last_move()
    }

    /// Returns whether it is white's turn to move
    ///
    /// # Returns
    /// Whether it is white's turn to move
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let mut game = ThreeCheckChess::default();
    /// assert!(game.is_white_turn());
    /// game.move_piece("e4").unwrap();
    /// assert!(!game.is_white_turn());
    /// ```
    ///
    fn is_white_turn(&self) -> bool {
        self.game.is_white_turn
    }

    /// Returns the halfmove clock of the game
    ///
    /// # Returns
    /// The halfmove clock of the game
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let game = ThreeCheckChess::default();
    /// let halfmove_clock = game.get_halfmove_clock();
    /// assert_eq!(halfmove_clock, 0);
    /// ```
    ///
    fn get_halfmove_clock(&self) -> u32 {
        self.game.halfmove_clock
    }

    /// Returns the fullmove number of the game
    ///
    /// # Returns
    /// The fullmove number of the game
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let game = ThreeCheckChess::default();
    /// let fullmove_number = game.get_fullmove_number();
    /// assert_eq!(fullmove_number, 1);
    /// ```
    ///
    fn get_fullmove_number(&self) -> u32 {
        self.game.fullmove_number
    }

    /// Returns the castling rights of the game
    ///
    /// # Returns
    /// The castling rights of the game
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let game = ThreeCheckChess::default();
    /// let castling_rights = game.get_castling_rights();
    /// assert_eq!(castling_rights, "KQkq");
    /// ```
    ///
    fn get_castling_rights(&self) -> String {
        let mut castling_rights = String::new();

        if self.game.castling_rights == 0 {
            castling_rights.push('-');
        } else {
            if self.game.castling_rights & 0b1000 != 0 {
                castling_rights.push('K');
            }
            if self.game.castling_rights & 0b0100 != 0 {
                castling_rights.push('Q');
            }
            if self.game.castling_rights & 0b0010 != 0 {
                castling_rights.push('k');
            }
            if self.game.castling_rights & 0b0001 != 0 {
                castling_rights.push('q');
            }
        }
        castling_rights
    }

    /// Returns the en passant square of the game
    ///
    /// # Returns
    /// The en passant square of the game
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let game = ThreeCheckChess::default();
    /// let en_passant = game.get_en_passant();
    /// assert_eq!(en_passant, None);
    /// ```
    ///
    fn get_en_passant(&self) -> Option<Square> {
        self.game.en_passant
    }

    /// Returns the starting FEN of the game
    ///
    /// # Returns
    /// A copy of the starting FEN of the game
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::Variant;
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let game = ThreeCheckChess::default();
    /// let starting_fen = game.get_starting_fen();
    /// assert_eq!(
    ///     starting_fen,
    ///     "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 3+3 0 1"
    /// );
    /// ```
    ///
    fn get_starting_fen(&self) -> String {
        let parts = self
            .game
            .starting_fen
            .split_whitespace()
            .collect::<Vec<_>>();
        if parts.len() == 6 {
            format!(
                "{} {} {} {} {}+{} {} {}",
                parts[0],
                parts[1],
                parts[2],
                parts[3],
                self.checks.0,
                self.checks.1,
                parts[4],
                parts[5]
            )
        } else {
            self.game.starting_fen.clone()
        }
    }

    /// Returns the status of the game
    ///
    /// # Returns
    /// The status of the game
    ///
    /// # Examples
    /// ```
    /// # use chess_lab::core::{GameStatus, Variant};
    /// # use chess_lab::variants::ThreeCheckChess;
    /// let game = ThreeCheckChess::default();
    /// let status = game.get_status();
    /// assert_eq!(status, GameStatus::InProgress);
    /// ```
    ///
    fn get_status(&self) -> GameStatus {
        self.game.status
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        core::DrawReason,
        parsing::{fen, pgn, square},
    };

    use super::*;

    #[test]
    fn test_three_check_name() {
        assert_eq!(ThreeCheckChess::name(), "Three-check");
    }

    #[test]
    fn test_default() {
        let variant = ThreeCheckChess::default();
        assert_eq!(
            variant.fen(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 3+3 0 1"
        );
        assert_eq!(variant.checks, (3, 3));
    }

    #[test]
    fn test_new() {
        let game = Game::default();
        let variant = ThreeCheckChess::new(game.clone());
        assert_eq!(
            variant.fen(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 3+3 0 1"
        );
        assert_eq!(variant.checks, (3, 3));
    }

    #[test]
    fn test_from_fen() {
        let lichess_fen = "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 3+3 0 3";
        let variant = ThreeCheckChess::from_fen(lichess_fen).unwrap();
        assert_eq!(variant.checks, (3, 3));
        assert_eq!(variant.game.en_passant, Some(square!("f6")));
        assert_eq!(variant.game.halfmove_clock, 0);
        assert_eq!(variant.game.fullmove_number, 3);
        assert_eq!(variant.fen(), lichess_fen);

        let standard_variant =
            ThreeCheckChess::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
                .unwrap();
        assert_eq!(standard_variant.checks, (3, 3));

        assert!(ThreeCheckChess::from_fen(
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 4+3 0 1"
        )
        .is_err());
        assert!(ThreeCheckChess::from_fen(
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 3x3 0 1"
        )
        .is_err());
    }

    #[test]
    fn test_from_pgn() {
        let variant: ThreeCheckChess = pgn!(
            "[Event \"Three-check\"]\n[Variant \"Three-check\"]\n\n1. e4 e5 2. Nf3 Nc6 3. Bb5 a6"
        );
        assert!(variant.pgn().contains("1. e4 e5 2. Nf3 Nc6 3. Bb5 a6"));
    }

    #[test]
    fn test_load() {
        let path = "data/three_check/ex1.pgn";
        let variant = ThreeCheckChess::load(path).unwrap();
        assert!(variant.pgn().contains("1. e4 e5 2. Nf3 Nc6 3. Bb5 a6"));
    }

    #[test]
    fn test_load_all() {
        let path = "data/three_check/ex2.pgn";
        let variants = ThreeCheckChess::load_all(path).unwrap();
        assert_eq!(variants.len(), 2);
    }

    #[test]
    fn test_move_piece() {
        let mut variant = ThreeCheckChess::default();
        let status = variant.move_piece("e4").unwrap();
        assert_eq!(status, GameStatus::InProgress);
        assert_eq!(
            variant.fen(),
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 3+3 0 1"
        );
    }

    #[test]
    fn test_get_piece_at() {
        let variant = ThreeCheckChess::default();
        let piece = variant.get_piece_at(square!("e2"));
        assert!(piece.is_some());
        assert_eq!(piece.unwrap().to_string(), "P");
    }

    #[test]
    fn test_get_legal_moves() {
        let variant = ThreeCheckChess::default();
        let legal_moves = variant.get_legal_moves(square!("e2"));
        assert!(legal_moves.iter().any(|m| m.to_string() == "e4"));
        assert!(legal_moves.iter().any(|m| m.to_string() == "e3"));
    }

    #[test]
    fn test_undo_redo() {
        let mut variant = ThreeCheckChess::default();
        variant.move_piece("e4").unwrap();
        variant.undo();
        assert_eq!(
            variant.fen(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 3+3 0 1"
        );
        variant.redo();
        assert_eq!(
            variant.fen(),
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 3+3 0 1"
        );
    }

    #[test]
    fn test_save() {
        let mut variant = ThreeCheckChess::default();
        let path = "data/three_check/test_save.pgn";

        variant.move_piece("e4").unwrap();
        variant.save(path, true).unwrap();

        let saved_pgn = std::fs::read_to_string(path).unwrap();
        let pgn = format!(
            "[Event \"Three-check\"]\n[Variant \"Three-check\"]\n\n{}",
            saved_pgn.trim()
        );
        let loaded_variant = ThreeCheckChess::from_pgn(&pgn).unwrap();
        assert_eq!(variant.fen(), loaded_variant.fen());

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn test_resign() {
        let mut variant = ThreeCheckChess::default();

        variant.resign(Color::White);
        assert_eq!(
            variant.get_status(),
            GameStatus::BlackWins(WinReason::Resignation)
        );
    }

    #[test]
    fn test_draw() {
        let mut variant = ThreeCheckChess::default();

        variant.draw();
        assert_eq!(
            variant.get_status(),
            GameStatus::Draw(DrawReason::Agreement)
        );
    }

    #[test]
    fn test_lost_on_time() {
        let mut variant = ThreeCheckChess::default();

        variant.lost_on_time(Color::Black);
        assert_eq!(variant.get_status(), GameStatus::WhiteWins(WinReason::Time));
    }

    #[test]
    fn test_minified_fen() {
        let variant = ThreeCheckChess::default();
        let minified_fen = variant.get_minified_fen();
        assert_eq!(minified_fen, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR");
    }

    #[test]
    fn test_get_last_move() {
        let mut variant = ThreeCheckChess::default();
        assert_eq!(variant.get_last_move(), None);

        variant.move_piece("e4").unwrap();
        let last_move = variant.get_last_move();
        assert!(last_move.is_some());
        assert_eq!(last_move.unwrap().to_string(), "e4");
    }

    #[test]
    fn test_is_white_turn() {
        let mut variant = ThreeCheckChess::default();
        assert!(variant.is_white_turn());

        variant.move_piece("e4").unwrap();
        assert!(!variant.is_white_turn());
    }

    #[test]
    fn test_get_castling_rights() {
        let mut variant = ThreeCheckChess::default();
        let castling_rights = variant.get_castling_rights();
        assert_eq!(castling_rights, "KQkq");

        variant = fen!("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w - - 0 1");
        let castling_rights = variant.get_castling_rights();
        assert_eq!(castling_rights, "-");
    }

    #[test]
    fn test_get_en_passant() {
        let mut variant = ThreeCheckChess::default();
        assert_eq!(variant.get_en_passant(), None);

        variant.move_piece("e4").unwrap();
        variant.move_piece("d5").unwrap();
        variant.move_piece("e5").unwrap();
        variant.move_piece("f5").unwrap();
        assert_eq!(variant.get_en_passant().unwrap(), square!("f6"));
    }

    #[test]
    fn test_get_halfmove_clock() {
        let variant = ThreeCheckChess::default();
        assert_eq!(variant.get_halfmove_clock(), 0);
    }

    #[test]
    fn test_get_fullmove_number() {
        let variant = ThreeCheckChess::default();
        assert_eq!(variant.get_fullmove_number(), 1);
    }

    #[test]
    fn test_get_starting_fen() {
        let variant = ThreeCheckChess::default();
        let starting_fen = variant.get_starting_fen();

        assert_eq!(
            starting_fen,
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 3+3 0 1"
        );
    }

    #[test]
    fn test_get_status() {
        let variant = ThreeCheckChess::default();
        assert_eq!(variant.get_status(), GameStatus::InProgress);
    }

    #[test]
    fn test_check_decrements_remaining_counter() {
        let mut game = ThreeCheckChess::from_fen("4k3/8/8/8/8/8/4Q3/4K3 w - - 3+3 0 1").unwrap();

        let status = game.move_piece("Qe7+").unwrap();

        assert_eq!(status, GameStatus::InProgress);
        assert_eq!(game.checks, (2, 3));
    }

    #[test]
    fn test_third_check_wins() {
        let mut game = ThreeCheckChess::from_fen("4k3/8/8/8/8/8/4Q3/4K3 w - - 1+3 0 1").unwrap();

        let status = game.move_piece("Qe7+").unwrap();

        assert_eq!(status, GameStatus::WhiteWins(WinReason::Checkmate));
        assert_eq!(game.checks, (0, 3));
    }

    #[test]
    fn test_undo_redo_adjusts_checks() {
        let mut game = ThreeCheckChess::from_fen("4k3/8/8/8/8/8/4Q3/4K3 w - - 3+3 0 1").unwrap();

        game.move_piece("Qe7+").unwrap();
        assert_eq!(game.checks, (2, 3));

        game.undo();
        assert_eq!(game.checks, (3, 3));

        game.redo();
        assert_eq!(game.checks, (2, 3));
    }
}
