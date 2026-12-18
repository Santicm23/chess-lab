use chess_lab_parsing::{PgnRule, parse_pgn_document, parse_square, validate_fen};
use proc_macro::TokenStream;
use quote::quote;
use syn::{LitStr, parse_macro_input};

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

/// Validates a PGN literal at compile time and constructs the type inferred
/// from the surrounding context.
///
/// ```ignore
/// use chess_lab::{logic::Game, parsing::pgn};
/// use chess_lab::variants::StandardChess;
///
/// let game: Game = pgn!("1. e4 e5");
/// let standard: StandardChess = pgn!("1. e4 e5");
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
