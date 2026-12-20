mod symbol;

use {
    symbol::Symbol,
    syn::{DeriveInput, parse_macro_input},
};

#[proc_macro_derive(
    Symbol,
    attributes(
        has_arguments,
        has_original_path,
        value,
        manual_grow_tree,
        manual_parse_detail
    )
)]
pub fn symbol(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input: DeriveInput = parse_macro_input!(input as DeriveInput);
    let input: Symbol = input.into();
    let token_stream: proc_macro2::TokenStream = input.into();
    token_stream.into()
}
