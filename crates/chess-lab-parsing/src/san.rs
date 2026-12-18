use crate::errors::ParsingSanError;

/// A piece named in a SAN move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SanPiece {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

/// The side a SAN castling move refers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SanCastle {
    KingSide,
    QueenSide,
}

/// The syntax of a SAN move, independent of any board state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SanMove {
    pub piece: SanPiece,
    /// (`file`, `rank`) as zero-based indices.
    pub from: (Option<u8>, Option<u8>),
    /// (`file`, `rank`) as zero-based indices. `None` for castling moves.
    pub to: Option<(u8, u8)>,
    /// Whether the SAN string contains an explicit capture marker.
    pub capture: bool,
    pub promotion: Option<SanPiece>,
    pub castle: Option<SanCastle>,
    pub check: bool,
    pub checkmate: bool,
}

/// Parses the syntax of a SAN move.
///
/// Board-dependent questions (ambiguity, legality, en passant, castling
/// rights) are intentionally left to the caller.
pub fn parse_san(input: &str) -> Result<SanMove, ParsingSanError> {
    let bytes = input.as_bytes();
    if bytes.is_empty() || bytes[0] == b'x' {
        return Err(ParsingSanError::InvalidMove(input.to_string()));
    }

    let mut end = bytes.len();
    let mut check = false;
    let mut checkmate = false;
    match bytes[end - 1] {
        b'+' => {
            check = true;
            end -= 1;
        }
        b'#' => {
            checkmate = true;
            end -= 1;
        }
        _ => (),
    }

    let core = &input[..end];
    if core.is_empty() {
        return Err(ParsingSanError::InvalidMove(input.to_string()));
    }

    if core == "O-O" || core == "O-O-O" {
        return Ok(SanMove {
            piece: SanPiece::King,
            from: (None, None),
            to: None,
            capture: false,
            promotion: None,
            castle: Some(if core == "O-O" {
                SanCastle::KingSide
            } else {
                SanCastle::QueenSide
            }),
            check,
            checkmate,
        });
    }

    let (mut body, mut promotion) = (core, None);
    let body_bytes = body.as_bytes();
    if body_bytes.len() >= 2 && body_bytes[body_bytes.len() - 2] == b'=' {
        let promo_char = body_bytes[body_bytes.len() - 1] as char;
        let piece = match promo_char {
            'N' => SanPiece::Knight,
            'B' => SanPiece::Bishop,
            'R' => SanPiece::Rook,
            'Q' => SanPiece::Queen,
            _ => return Err(ParsingSanError::InvalidPromotion(promo_char)),
        };
        promotion = Some(piece);
        body = &body[..body.len() - 2];
    }

    if body.len() < 2 {
        return Err(ParsingSanError::InvalidMove(input.to_string()));
    }
    let body_bytes = body.as_bytes();
    let to_file = body_bytes[body_bytes.len() - 2];
    let to_rank = body_bytes[body_bytes.len() - 1];
    if !('a'..='h').contains(&(to_file as char)) || !('1'..='8').contains(&(to_rank as char)) {
        return Err(ParsingSanError::InvalidMove(input.to_string()));
    }
    let to = Some((to_file - b'a', to_rank - b'1'));
    let prefix = &body[..body.len() - 2];

    let mut chars = prefix.chars().peekable();
    let mut piece = SanPiece::Pawn;
    if let Some(&c) = chars.peek() {
        if let Some(parsed) = piece_from_char(c) {
            piece = parsed;
            chars.next();
        }
    }

    let mut from_file = None;
    if let Some(&c) = chars.peek() {
        if ('a'..='h').contains(&c) {
            from_file = Some(c as u8 - b'a');
            chars.next();
        }
    }

    let mut from_rank = None;
    if let Some(&c) = chars.peek() {
        if ('1'..='8').contains(&c) {
            from_rank = Some(c as u8 - b'1');
            chars.next();
        }
    }

    let mut capture = false;
    if let Some(&c) = chars.peek() {
        if c == 'x' {
            capture = true;
            chars.next();
        }
    }

    if chars.next().is_some() || (promotion.is_some() && piece != SanPiece::Pawn) {
        return Err(ParsingSanError::InvalidMove(input.to_string()));
    }

    Ok(SanMove {
        piece,
        from: (from_file, from_rank),
        to,
        capture,
        promotion,
        castle: None,
        check,
        checkmate,
    })
}

fn piece_from_char(c: char) -> Option<SanPiece> {
    match c {
        'P' => Some(SanPiece::Pawn),
        'N' => Some(SanPiece::Knight),
        'B' => Some(SanPiece::Bishop),
        'R' => Some(SanPiece::Rook),
        'Q' => Some(SanPiece::Queen),
        'K' => Some(SanPiece::King),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_simple_and_disambiguated_moves() {
        assert_eq!(
            parse_san("e4").unwrap(),
            SanMove {
                piece: SanPiece::Pawn,
                from: (None, None),
                to: Some((4, 3)),
                capture: false,
                promotion: None,
                castle: None,
                check: false,
                checkmate: false,
            }
        );
        let move_ = parse_san("Nbd2").unwrap();
        assert_eq!(move_.piece, SanPiece::Knight);
        assert_eq!(move_.from, (Some(1), None));
        assert_eq!(move_.to, Some((3, 1)));

        let move_ = parse_san("N1d2").unwrap();
        assert_eq!(move_.from, (None, Some(0)));
    }

    #[test]
    fn parses_captures_promotions_and_checks() {
        let move_ = parse_san("exd5").unwrap();
        assert_eq!(move_.piece, SanPiece::Pawn);
        assert_eq!(move_.from, (Some(4), None));
        assert!(move_.capture);

        let move_ = parse_san("e8=Q").unwrap();
        assert_eq!(move_.promotion, Some(SanPiece::Queen));
        assert_eq!(move_.to, Some((4, 7)));

        let move_ = parse_san("Qxf7#").unwrap();
        assert_eq!(move_.piece, SanPiece::Queen);
        assert_eq!(move_.to, Some((5, 6)));
        assert!(move_.capture);
        assert!(move_.checkmate);
    }

    #[test]
    fn parses_castling() {
        assert_eq!(parse_san("O-O").unwrap().castle, Some(SanCastle::KingSide));
        assert_eq!(
            parse_san("O-O-O+").unwrap().castle,
            Some(SanCastle::QueenSide)
        );
    }

    #[test]
    fn rejects_invalid_san() {
        assert!(parse_san("").is_err());
        assert!(parse_san("xe4").is_err());
        assert!(parse_san("e9").is_err());
        assert!(parse_san("e8=K").is_err());
        assert!(parse_san("Ne8=Q").is_err());
        assert!(parse_san("O-O-O-O").is_err());
    }
}
