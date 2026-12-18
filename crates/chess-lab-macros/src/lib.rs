use chess_lab_parsing::{parse_square, validate_fen};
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
