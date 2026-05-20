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
