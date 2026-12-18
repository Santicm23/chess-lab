//! Pure PGN syntax parsing.
//!
//! This module turns PGN text into a neutral syntax tree. Building a game from
//! that tree happens in the main `chess-lab` crate.

use pest::{Parser, iterators::Pair};
use pest_derive::Parser;

use crate::errors::ParsingPgnError;

#[derive(Parser)]
#[grammar = "./src/pgn/pgn.pest"]
struct PgnParser;

/// The PGN grammar rule a node came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PgnRule {
    Pgn,
    Metadata,
    Key,
    Value,
    Sequence,
    Line,
    WhiteSequence,
    BlackSequence,
    Subsequence,
    HalfSequence,
    HalfSubsequence,
    MultiSubsequence,
    MultiHalfSubsequence,
    FullMove,
    PartialMove,
    HalfMove,
    Move,
    MoveNumber,
    SecondMoveNumber,
    Comment,
    Result,
    Other,
}

/// A node in the PGN syntax tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PgnNode {
    pub rule: PgnRule,
    pub text: String,
    pub children: Vec<PgnNode>,
}

/// A parsed PGN file containing one or more games.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PgnDocument {
    pub games: Vec<PgnNode>,
}

/// Parses PGN text into a syntax tree without constructing any chess objects.
pub fn parse_pgn_document(input: &str) -> Result<PgnDocument, ParsingPgnError> {
    let file = PgnParser::parse(Rule::pgn_file, input)
        .map_err(|err| ParsingPgnError::InvalidPgn(err.to_string()))?
        .next()
        .ok_or_else(|| ParsingPgnError::InvalidPgn(input.to_string()))?;

    let games = file
        .into_inner()
        .filter(|pair| pair.as_rule() == Rule::pgn)
        .map(to_node)
        .collect();

    Ok(PgnDocument { games })
}

fn to_node(pair: Pair<Rule>) -> PgnNode {
    let rule = map_rule(pair.as_rule());
    let text = pair.as_span().as_str().to_string();
    let children = pair.into_inner().map(to_node).collect();
    PgnNode {
        rule,
        text,
        children,
    }
}

fn map_rule(rule: Rule) -> PgnRule {
    match rule {
        Rule::pgn => PgnRule::Pgn,
        Rule::metadata => PgnRule::Metadata,
        Rule::key => PgnRule::Key,
        Rule::value => PgnRule::Value,
        Rule::sequence => PgnRule::Sequence,
        Rule::line => PgnRule::Line,
        Rule::white_sequence => PgnRule::WhiteSequence,
        Rule::black_sequence => PgnRule::BlackSequence,
        Rule::subsequence => PgnRule::Subsequence,
        Rule::half_sequence => PgnRule::HalfSequence,
        Rule::half_subsequence => PgnRule::HalfSubsequence,
        Rule::multi_subsequence => PgnRule::MultiSubsequence,
        Rule::multi_half_subsequence => PgnRule::MultiHalfSubsequence,
        Rule::full_move => PgnRule::FullMove,
        Rule::partial_move => PgnRule::PartialMove,
        Rule::half_move => PgnRule::HalfMove,
        Rule::r#move => PgnRule::Move,
        Rule::move_number => PgnRule::MoveNumber,
        Rule::second_move_number => PgnRule::SecondMoveNumber,
        Rule::COMMENT => PgnRule::Comment,
        Rule::result => PgnRule::Result,
        _ => PgnRule::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tags_and_moves() {
        let document = parse_pgn_document("[Event \"test\"]\n1. e4 e5 2. Nf3").unwrap();
        assert_eq!(document.games.len(), 1);

        let game = &document.games[0];
        assert_eq!(game.rule, PgnRule::Pgn);

        let metadata = game
            .children
            .iter()
            .find(|node| node.rule == PgnRule::Metadata)
            .unwrap();
        assert_eq!(metadata.children[0].text, "Event");
        assert_eq!(metadata.children[1].text, "test");

        fn find<'a>(node: &'a PgnNode, rule: PgnRule) -> Option<&'a PgnNode> {
            if node.rule == rule {
                return Some(node);
            }
            node.children.iter().find_map(|child| find(child, rule))
        }

        let sequence = game
            .children
            .iter()
            .find(|node| node.rule == PgnRule::Sequence)
            .unwrap();
        let full_move = find(sequence, PgnRule::FullMove).unwrap();
        let moves: Vec<&str> = full_move
            .children
            .iter()
            .filter(|node| node.rule == PgnRule::Move)
            .map(|node| node.text.as_str())
            .collect();
        assert_eq!(moves, ["e4", "e5"]);
    }

    #[test]
    fn parses_multiple_games() {
        let document =
            parse_pgn_document("[Event \"one\"]\n1. e4 e5\n\n[Event \"two\"]\n1. d4 d5").unwrap();
        assert_eq!(document.games.len(), 2);
    }

    #[test]
    fn rejects_invalid_pgn() {
        assert!(parse_pgn_document("this is not pgn").is_err());
    }
}
