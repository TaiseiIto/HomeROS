use {
    proc_macro2::{Span, TokenStream},
    quote::quote,
    syn::DeriveInput,
};

pub struct Symbol;

impl From<DeriveInput> for Symbol {
    fn from(derive_input: DeriveInput) -> Self {
        Self
    }
}

impl From<Symbol> for TokenStream {
    fn from(symbol: Symbol) -> Self {
        quote! {}
    }
}
