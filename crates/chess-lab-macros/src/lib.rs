use chess_lab_parsing::{PgnRule, parse_pgn_document, parse_square, validate_fen};
use proc_macro::TokenStream;
use quote::quote;
use syn::{LitStr, parse_macro_input};

/// Constructs a [`::chess_lab::core::Square`] from a chess-square string literal.
///
/// The input is validated and converted while the macro is being expanded,
/// so an invalid square such as `"i1"` produces a compile-time error.
///
/// # Examples
///
/// ```rust
/// use chess_lab::core::Square;
/// use chess_lab::parsing::square;
///
/// let a1: Square = square!("a1");
/// let h8 = square!("h8");
///
/// assert_eq!(a1.to_string(), "a1");
/// assert_eq!((h8.file, h8.rank), (7, 7));
/// ```
#[proc_macro]
pub fn square(input: TokenStream) -> TokenStream {
    let lit = parse_macro_input!(input as LitStr);
    let value = lit.value();

    match parse_square(&value) {
        Ok((file, rank)) => quote! {
            ::chess_lab::core::Square::new(#file, #rank).unwrap()
        }
        .into(),
        Err(err) => syn::Error::new_spanned(lit, err.to_string())
            .to_compile_error()
            .into(),
    }
}

/// Parses and validates a Forsyth-Edwards Notation (FEN) string at compile time,
/// then constructs the value inferred from the surrounding context.
///
/// The macro can produce a [`&str`] literal or any type implementing
/// [`::chess_lab::parsing::fen::FromFen`], such as [`::chess_lab::logic::Game`]
/// or a chess variant. Invalid FEN syntax or fields are reported while the
/// macro expands.
///
/// # Examples
///
/// ```rust
/// use chess_lab::logic::Game;
/// use chess_lab::parsing::fen;
/// use chess_lab::variants::StandardChess;
///
/// let validated: &str = fen!("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
/// let game: Game = fen!("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
/// let standard: StandardChess =
///     fen!("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
///
/// assert_eq!(validated.starts_with("rnbqkbnr"), true);
/// assert_eq!(game.fen(), validated);
/// assert_eq!(standard.fen(), validated);
/// ```
#[proc_macro]
pub fn fen(input: TokenStream) -> TokenStream {
    let lit = parse_macro_input!(input as LitStr);
    let value = lit.value();

    match validate_fen(&value) {
        Ok(()) => quote! { ::chess_lab::parsing::fen::from_fen(#lit) }.into(),
        Err(err) => syn::Error::new_spanned(lit, err.to_string())
            .to_compile_error()
            .into(),
    }
}

/// Parses and validates a Portable Game Notation (PGN) string at compile time,
/// then constructs the value inferred from the surrounding context.
///
/// The macro can produce a [`&str`] literal or any type implementing
/// [`::chess_lab::parsing::pgn::FromPgn`], such as [`::chess_lab::logic::Game`]
/// or a chess variant. Invalid PGN syntax and invalid `FEN` tags are reported
/// while the macro expands.
///
/// # Examples
///
/// ```rust
/// use chess_lab::logic::Game;
/// use chess_lab::parsing::pgn;
/// use chess_lab::variants::StandardChess;
///
/// let moves: &str = pgn!("1. e4 e5 2. Nf3 Nc6");
/// let game: Game = pgn!("1. e4 e5 2. Nf3 Nc6");
/// let standard: StandardChess = pgn!("1. e4 e5 2. Nf3 Nc6");
///
/// assert!(game.pgn().contains(moves));
/// assert!(standard.pgn().contains(moves));
/// ```
#[proc_macro]
pub fn pgn(input: TokenStream) -> TokenStream {
    let lit = parse_macro_input!(input as LitStr);
    let value = lit.value();

    match parse_pgn_document(&value).and_then(|document| {
        for game in document.games {
            for metadata in game
                .children
                .into_iter()
                .filter(|node| node.rule == PgnRule::Metadata)
            {
                let mut fields = metadata.children.into_iter();
                let key = fields.next().map(|node| node.text);
                let field_value = fields.next().map(|node| node.text);
                if key.as_deref() == Some("FEN") {
                    validate_fen(field_value.as_deref().unwrap_or("")).map_err(|err| {
                        chess_lab_parsing::errors::ParsingPgnError::InvalidPgn(format!(
                            "invalid FEN tag: {err}"
                        ))
                    })?;
                }
            }
        }
        Ok(())
    }) {
        Ok(()) => quote! { ::chess_lab::parsing::pgn::from_pgn(#lit) }.into(),
        Err(err) => syn::Error::new_spanned(lit, err.to_string())
            .to_compile_error()
            .into(),
    }
}
