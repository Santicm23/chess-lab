use crate::errors::ParsingSquareError;

pub fn parse_square(square: &str) -> Result<(u8, u8), ParsingSquareError> {
    if square.len() != 2 {
        return Err(ParsingSquareError::InvalidSquare(square.to_string()));
    }

    let file_char = square.chars().nth(0).unwrap();
    let rank_char = square.chars().nth(1).unwrap();

    if !('a'..='h').contains(&file_char) {
        return Err(ParsingSquareError::InvalidFile(file_char.to_string()));
    }

    if !('1'..='8').contains(&rank_char) {
        return Err(ParsingSquareError::InvalidRank(rank_char.to_string()));
    }

    let file = (file_char as u8) - ('a' as u8);
    let rank = (rank_char as u8) - ('1' as u8);

    Ok((file, rank))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_square() {
        assert_eq!(parse_square("a1").unwrap(), (0, 0));
        assert_eq!(parse_square("h8").unwrap(), (7, 7));
        assert_eq!(parse_square("e4").unwrap(), (4, 3));
    }

    #[test]
    fn rejects_wrong_length() {
        assert_eq!(
            parse_square("e"),
            Err(ParsingSquareError::InvalidSquare("e".to_string()))
        );
        assert_eq!(
            parse_square("e44"),
            Err(ParsingSquareError::InvalidSquare("e44".to_string()))
        );
    }

    #[test]
    fn rejects_invalid_file() {
        assert_eq!(
            parse_square("i1"),
            Err(ParsingSquareError::InvalidFile("i".to_string()))
        );
    }

    #[test]
    fn rejects_invalid_rank() {
        assert_eq!(
            parse_square("a9"),
            Err(ParsingSquareError::InvalidRank("9".to_string()))
        );
    }
}
