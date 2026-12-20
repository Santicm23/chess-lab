use crate::errors::ParsingFenError;

/// Validates a FEN string.
///
/// This checks the 6 FEN fields and basic piece-placement legality:
/// - 8 ranks with 8 squares each
/// - valid piece characters
/// - exactly one white king and one black king
/// - valid active color, castling rights, en passant square, and clocks
pub fn validate_fen(fen: &str) -> Result<(), ParsingFenError> {
    let parts: Vec<&str> = fen.split_whitespace().collect();

    if parts.len() != 6 && parts.len() != 7 {
        return Err(ParsingFenError::InvalidFenStructure(parts.len()));
    }

    validate_piece_placement(parts[0])?;
    validate_turn(parts[1])?;
    validate_castling(parts[2])?;
    validate_en_passant(parts[3])?;

    if parts.len() == 7 {
        parse_three_check_field(parts[4])?;
        validate_halfmove(parts[5])?;
        validate_fullmove(parts[6])?;
    } else {
        validate_halfmove(parts[4])?;
        validate_fullmove(parts[5])?;
    }
    Ok(())
}

/// The active color in a FEN string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FenColor {
    White,
    Black,
}

/// The parsed fields of a FEN string, using parsing-crate types only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FenFields<'a> {
    pub placement: &'a str,
    pub turn: FenColor,
    pub castling: &'a str,
    /// (`file`, `rank`) as zero-based indices, or `None` for `-`.
    pub en_passant: Option<(u8, u8)>,
    pub halfmove: u32,
    pub fullmove: u32,
}

/// Validates and parses a FEN string into its six fields.
pub fn parse_fen_fields(fen: &str) -> Result<FenFields<'_>, ParsingFenError> {
    validate_fen(fen)?;

    let mut parts = fen.split(' ');
    let placement = parts.next().unwrap();
    let turn = match parts.next().unwrap() {
        "w" => FenColor::White,
        _ => FenColor::Black,
    };
    let castling = parts.next().unwrap();
    let en_passant = {
        let square = parts.next().unwrap();
        if square == "-" {
            None
        } else {
            let bytes = square.as_bytes();
            Some((bytes[0] - b'a', bytes[1] - b'1'))
        }
    };
    let parts_remaining = fen.split_whitespace().collect::<Vec<_>>();
    let (halfmove_index, fullmove_index) = if parts_remaining.len() == 7 {
        (5, 6)
    } else {
        (4, 5)
    };
    let halfmove = parts_remaining[halfmove_index].parse::<u32>().unwrap();
    let fullmove = parts_remaining[fullmove_index].parse::<u32>().unwrap();

    Ok(FenFields {
        placement,
        turn,
        castling,
        en_passant,
        halfmove,
        fullmove,
    })
}

/// Converts a supported 7-field variant FEN to standard 6-field FEN,
/// discarding the variant-specific check field.
pub fn normalize_variant_fen(fen: &str) -> String {
    let parts = fen.split_whitespace().collect::<Vec<_>>();
    if parts.len() == 7 {
        format!(
            "{} {} {} {} {} {}",
            parts[0], parts[1], parts[2], parts[3], parts[5], parts[6]
        )
    } else {
        fen.to_string()
    }
}

/// Parses the Three-Check remaining-check field in `White+Black` form.
pub fn parse_three_check_field(field: &str) -> Result<(u8, u8), ParsingFenError> {
    let mut parts = field.split('+');
    let white = parts
        .next()
        .ok_or_else(|| ParsingFenError::InvalidThreeCheckField(field.to_string()))?;
    let black = parts
        .next()
        .ok_or_else(|| ParsingFenError::InvalidThreeCheckField(field.to_string()))?;

    if parts.next().is_some() || white.is_empty() || black.is_empty() {
        return Err(ParsingFenError::InvalidThreeCheckField(field.to_string()));
    }

    let parse_count = |value: &str| {
        let count = value
            .parse::<u8>()
            .map_err(|_| ParsingFenError::InvalidThreeCheckCount(value.to_string()))?;
        if count <= 3 {
            Ok(count)
        } else {
            Err(ParsingFenError::InvalidThreeCheckCount(value.to_string()))
        }
    };

    Ok((parse_count(white)?, parse_count(black)?))
}

/// Validates the piece-placement field of a FEN string.
///
/// This checks that there are exactly 8 ranks of 8 squares, that every
/// character is a valid piece or empty-square count, and that each side has
/// exactly one king.
pub fn validate_piece_placement(placement: &str) -> Result<(), ParsingFenError> {
    let ranks: Vec<&str> = placement.split('/').collect();

    if ranks.len() != 8 {
        return Err(ParsingFenError::InvalidRanks(ranks.len()));
    }

    let mut white_kings = 0u32;
    let mut black_kings = 0u32;

    for (rank_idx, rank) in ranks.iter().enumerate() {
        let rank_num = 8 - rank_idx; // FEN rank 8 is index 0
        let mut file_count = 0u32;

        for ch in rank.chars() {
            match ch {
                '1'..='8' => {
                    file_count += ch.to_digit(10).unwrap();
                }
                'P' | 'N' | 'B' | 'R' | 'Q' | 'p' | 'n' | 'b' | 'r' | 'q' => file_count += 1,
                'K' => {
                    white_kings += 1;
                    file_count += 1;
                }
                'k' => {
                    black_kings += 1;
                    file_count += 1;
                }
                _ => {
                    return Err(ParsingFenError::InvalidPieceCharacter(
                        ch,
                        rank_num,
                        (*rank).to_string(),
                    ));
                }
            }
        }

        if file_count != 8 {
            return Err(ParsingFenError::InvalidRankSize {
                rank: rank_num,
                value: (*rank).to_string(),
                count: file_count,
            });
        }
    }

    if white_kings != 1 {
        return Err(ParsingFenError::WhiteKingCount(white_kings));
    }
    if black_kings != 1 {
        return Err(ParsingFenError::BlackKingCount(black_kings));
    }
    Ok(())
}

fn validate_turn(turn: &str) -> Result<(), ParsingFenError> {
    match turn {
        "w" | "b" => Ok(()),
        _ => Err(ParsingFenError::InvalidActiveColor(turn.to_string())),
    }
}

fn validate_castling(castling: &str) -> Result<(), ParsingFenError> {
    if castling == "-" {
        return Ok(());
    } else if castling.is_empty() {
        return Err(ParsingFenError::EmptyCastlingRights);
    }

    let valid_chars = ['K', 'Q', 'k', 'q'];
    let mut seen = [false; 4];

    for ch in castling.chars() {
        match valid_chars.iter().position(|&c| c == ch) {
            Some(i) if seen[i] => {
                return Err(ParsingFenError::DuplicateCastlingRight(ch));
            }
            Some(i) => seen[i] = true,
            None => {
                return Err(ParsingFenError::InvalidCastlingRights(castling.to_string()));
            }
        }
    }
    Ok(())
}

fn validate_en_passant(ep: &str) -> Result<(), ParsingFenError> {
    if ep == "-" {
        return Ok(());
    }
    let chars: Vec<char> = ep.chars().collect();
    if chars.len() != 2 {
        return Err(ParsingFenError::InvalidEnPassant(ep.to_string()));
    }
    let (file, rank) = (chars[0], chars[1]);
    if !('a'..='h').contains(&file) {
        return Err(ParsingFenError::InvalidEnPassant(ep.to_string()));
    }
    if rank != '3' && rank != '6' {
        return Err(ParsingFenError::EnPassantSquareWrongRank(ep.to_string()));
    }
    Ok(())
}

fn validate_halfmove(hm: &str) -> Result<(), ParsingFenError> {
    match hm.parse::<u32>() {
        Ok(n) if n > 150 => Err(ParsingFenError::HalfmoveClockTooHigh(hm.to_string())),
        Err(_) => Err(ParsingFenError::InvalidHalfmoveClock(hm.to_string())),
        Ok(_) => Ok(()),
    }
}

fn validate_fullmove(fm: &str) -> Result<(), ParsingFenError> {
    match fm.parse::<u32>() {
        Ok(0) | Err(_) => Err(ParsingFenError::InvalidFullmoveNumber(fm.to_string())),
        Ok(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_starting_position() {
        assert!(validate_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").is_ok());
    }

    #[test]
    fn accepts_common_positions() {
        assert!(
            validate_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1").is_ok()
        );
        assert!(validate_fen("8/8/8/8/8/8/8/4K2k w - - 0 1").is_ok());
    }

    #[test]
    fn parses_fen_fields() {
        let fields =
            parse_fen_fields("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 7 12")
                .unwrap();
        assert_eq!(fields.turn, FenColor::Black);
        assert_eq!(fields.castling, "KQkq");
        assert_eq!(fields.en_passant, Some((4, 2)));
        assert_eq!((fields.halfmove, fields.fullmove), (7, 12));

        let fields = parse_fen_fields("8/8/8/8/8/8/8/4K2k w - - 0 1").unwrap();
        assert_eq!(fields.turn, FenColor::White);
        assert_eq!(fields.en_passant, None);
    }

    #[test]
    fn validates_piece_placement_directly() {
        assert!(validate_piece_placement("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR").is_ok());
        assert_eq!(
            validate_piece_placement("8/8/8/8/8/8/8/8").unwrap_err(),
            ParsingFenError::WhiteKingCount(0)
        );
        assert_eq!(
            validate_piece_placement("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR/8").unwrap_err(),
            ParsingFenError::InvalidRanks(9)
        );
        assert_eq!(
            validate_piece_placement("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBN").unwrap_err(),
            ParsingFenError::InvalidRankSize {
                rank: 1,
                value: "RNBQKBN".to_string(),
                count: 7,
            }
        );
    }

    #[test]
    fn accepts_variant_extended_fen_generically() {
        let fen = "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 3+3 0 3";
        assert!(validate_fen(fen).is_ok());

        let normalized = normalize_variant_fen(fen);
        let fields = parse_fen_fields(&normalized).unwrap();
        assert_eq!(fields.en_passant, Some((5, 5)));
        assert_eq!((fields.halfmove, fields.fullmove), (0, 3));
    }

    #[test]
    fn parses_three_check_field_for_variant_consumers() {
        assert_eq!(parse_three_check_field("3+3").unwrap(), (3, 3));
        assert_eq!(parse_three_check_field("1+2").unwrap(), (1, 2));
        assert!(matches!(
            parse_three_check_field("4+3"),
            Err(ParsingFenError::InvalidThreeCheckCount(_))
        ));
        assert!(matches!(
            parse_three_check_field("3x3"),
            Err(ParsingFenError::InvalidThreeCheckField(_))
        ));
        assert!(matches!(
            parse_three_check_field("3+"),
            Err(ParsingFenError::InvalidThreeCheckField(_))
        ));
    }

    #[test]
    fn rejects_wrong_field_count() {
        let err = validate_fen("bad fen").unwrap_err();
        assert_eq!(err, ParsingFenError::InvalidFenStructure(2));
    }

    #[test]
    fn rejects_wrong_field_count_for_short_fen() {
        let err = validate_fen("8/8/8/8/8/8/8/4K2k w - - 0").unwrap_err();
        assert_eq!(err, ParsingFenError::InvalidFenStructure(5));
    }

    #[test]
    fn rejects_invalid_turn() {
        let err = validate_fen("8/8/8/8/8/8/8/4K2k x - - 0 1").unwrap_err();
        assert_eq!(err, ParsingFenError::InvalidActiveColor("x".to_string()));
    }

    #[test]
    fn rejects_invalid_en_passant_rank() {
        let err = validate_fen("8/8/8/8/8/8/8/4K2k w - e4 0 1").unwrap_err();
        assert_eq!(
            err,
            ParsingFenError::EnPassantSquareWrongRank("e4".to_string())
        );
    }

    #[test]
    fn rejects_missing_king() {
        let err = validate_fen("8/8/8/8/8/8/8/4K3 w - - 0 1").unwrap_err();
        assert_eq!(err, ParsingFenError::BlackKingCount(0));
    }

    #[test]
    fn rejects_invalid_castling() {
        let err = validate_fen("8/8/8/8/8/8/8/4K2k w KK - 0 1").unwrap_err();
        assert_eq!(err, ParsingFenError::DuplicateCastlingRight('K'));
    }
}
