use {
    proc_macro2::{Span, TokenStream},
    quote::quote,
    std::collections::HashSet,
    syn::{
        AngleBracketedGenericArguments, Attribute, Data, DataEnum, DataStruct, DeriveInput, Expr,
        ExprLit, ExprRange, Fields, FieldsUnnamed, GenericArgument, Ident, Lit, Meta, MetaList,
        Path, PathArguments, PathSegment, RangeLimits, Type, TypeArray, TypePath, TypeTuple,
        Variant,
    },
};

pub struct Symbol {
    name: Ident,
    definition: Component,
    has_arguments: bool,
    has_original_path: bool,
    manual_grow_tree: bool,
    manual_parse_detail: bool,
}

impl Symbol {
    fn grow_tree(&self) -> Option<TokenStream> {
        (!self.manual_grow_tree).then_some({
            let grow_tree: TokenStream = self.definition.grow_tree(
                &Ident::new("self", Span::call_site()),
                self.has_arguments,
                self.has_original_path,
            );
            quote! {
                fn grow_tree(&self, tree: &mut tree::Node, current: &tree::Path) {
                    #grow_tree
                }
            }
        })
    }

    fn implement(&self) -> TokenStream {
        let name: &Ident = &self.name;
        let grow_tree: Option<TokenStream> = self.grow_tree();
        let parse_detail: Option<TokenStream> = self.parse_detail();
        let parse_overview: TokenStream = self.parse_overview();
        let parse_procedure: TokenStream = self.parse_procedure();
        quote! {
            impl #name {
                #grow_tree
                #parse_detail
                #parse_overview
                #parse_procedure
            }
        }
    }

    fn parse_detail(&self) -> Option<TokenStream> {
        (!self.manual_parse_detail).then_some({
            let parse_detail: TokenStream = self
                .definition
                .parse_detail(&Ident::new("self", Span::call_site()));
            quote! {
                fn parse_detail(&mut self, tree: &mut tree::Node, current: &tree::Path) {
                    #parse_detail
                }
            }
        })
    }

    fn parse_overview(&self) -> TokenStream {
        let parse_overview: TokenStream = self.definition.parse_overview();
        quote! {
            fn parse_overview(bytes: &[u8], read_all: bool) -> Option<(Self, &[u8])> {
                #parse_overview
            }
        }
    }

    fn parse_procedure(&self) -> TokenStream {
        let parse_procedure: TokenStream = self.definition.parse_procedure();
        quote! {
            fn parse_procedure<'a>(bytes: &'a [u8], read_all: bool, tree: &mut tree::Node, current: &tree::Path) -> Option<(Self, &'a [u8])> {
                #parse_procedure
            }
        }
    }
}

impl From<DeriveInput> for Symbol {
    fn from(derive_input: DeriveInput) -> Self {
        let DeriveInput {
            ref attrs,
            vis: _,
            ref ident,
            generics: _,
            data: _,
        } = derive_input;
        let (((has_arguments, has_original_path), manual_grow_tree), manual_parse_detail): (
            ((Vec<bool>, Vec<bool>), Vec<bool>),
            Vec<bool>,
        ) = attrs
            .iter()
            .map(|attribute| {
                if let Meta::Path(ref path) = attribute.meta
                    && let Some(ident) = path.get_ident()
                {
                    match ident.to_string().as_str() {
                        "has_arguments" => (((true, false), false), false),
                        "has_original_path" => (((false, true), false), false),
                        "manual_grow_tree" => (((false, false), true), false),
                        "manual_parse_detail" => (((false, false), false), true),
                        _ => (((false, false), false), false),
                    }
                } else {
                    (((false, false), false), false)
                }
            })
            .unzip();
        Self {
            name: ident.clone(),
            definition: derive_input.into(),
            has_arguments: has_arguments.contains(&true),
            has_original_path: has_original_path.contains(&true),
            manual_grow_tree: manual_grow_tree.contains(&true),
            manual_parse_detail: manual_parse_detail.contains(&true),
        }
    }
}

impl From<Symbol> for TokenStream {
    fn from(symbol: Symbol) -> Self {
        let implement: TokenStream = symbol.implement();
        quote! {
            #implement
        }
    }
}

pub enum Component {
    Array {
        unit: Box<Self>,
        size: usize,
    },
    Box(Box<Self>),
    Enum(Vec<Self>),
    FieldList,
    NameString,
    Option(Box<Self>),
    Part(Ident),
    PkgLength,
    Terminal {
        inner: Option<Ident>,
        values: HashSet<u8>,
    },
    Tuple {
        name: Option<Ident>,
        elements: Vec<Self>,
    },
    Vec(Box<Self>),
}

impl Component {
    fn grow_tree(
        &self,
        ident: &Ident,
        has_arguments: bool,
        has_original_path: bool,
    ) -> TokenStream {
        match self {
            Self::Array { unit, .. } => {
                let symbol: Ident = Ident::new("symbol", Span::call_site());
                let grow_tree: TokenStream =
                    unit.grow_tree(&symbol, has_arguments, has_original_path);
                quote! {
                    for #symbol in #ident {
                        #grow_tree
                    }
                }
            }
            Self::Box(component) => component.grow_tree(ident, has_arguments, has_original_path),
            Self::Enum(variants) => {
                let grow_trees: Vec<TokenStream> = variants
                    .iter()
                    .map(|variant| {
                        if let Self::Tuple { name, elements } = variant {
                            let (symbols, grow_trees): (Vec<Ident>, Vec<TokenStream>) = elements
                                .iter()
                                .enumerate()
                                .map(|(index, element)| {
                                    let symbol: Ident =
                                        Ident::new(&format!("symbol{}", index), Span::call_site());
                                    let grow_tree: TokenStream = element.grow_tree(
                                        &symbol,
                                        has_arguments,
                                        has_original_path,
                                    );
                                    (symbol, grow_tree)
                                })
                                .unzip();
                            quote! {
                                Self::#name(#(#symbols),*) => { #(#grow_trees)* }
                            }
                        } else {
                            panic!();
                        }
                    })
                    .collect();
                quote! {
                    match #ident {
                        #(#grow_trees)*
                    }
                }
            }
            Self::FieldList => quote! {
                #ident.grow_tree(tree, current);
            },
            Self::NameString | Self::PkgLength | Self::Terminal { .. } => {
                quote! {}
            }
            Self::Option(component) => {
                let symbol: Ident = Ident::new("symbol", Span::call_site());
                let grow_tree: TokenStream =
                    component.grow_tree(&symbol, has_arguments, has_original_path);
                quote! {
                    if let Some(#symbol) = #ident {
                        #grow_tree
                    }
                }
            }
            Self::Part(_) => quote! {
                #ident.grow_tree(tree, current);
            },
            Self::Tuple { name, elements } => {
                let elements: Vec<(
                    TokenStream, // let
                    Vec<(
                        Ident,       // symbol
                        TokenStream, // grow_tree
                        bool,        // is_name_string
                        bool,        // is_field_list
                    )>,
                )> = elements
                    .iter()
                    .enumerate()
                    .map(|(element_index, element)| {
                        if let Self::Array { unit, size } = element {
                            let elements: Vec<(
                                Ident,       // symbol
                                TokenStream, // grow_tree
                                bool,        // is_name_string
                                bool,        // is_field_list
                            )> = (0..*size)
                                .map(|array_index| {
                                    let symbol: Ident = Ident::new(
                                        &format!("symbol{}_{}", element_index, array_index),
                                        Span::call_site(),
                                    );
                                    let grow_tree: TokenStream =
                                        unit.grow_tree(&symbol, has_arguments, has_original_path);
                                    (
                                        symbol,
                                        grow_tree,
                                        matches!(&**unit, Self::NameString),
                                        matches!(&**unit, Self::FieldList),
                                    )
                                })
                                .collect();
                            let symbols: Vec<&Ident> =
                                elements.iter().map(|(symbol, ..)| symbol).collect();
                            (quote! { [#(#symbols),*] }, elements)
                        } else {
                            let symbol: Ident =
                                Ident::new(&format!("symbol{}", element_index), Span::call_site());
                            let grow_tree: TokenStream =
                                element.grow_tree(&symbol, has_arguments, has_original_path);
                            (
                                quote! { #symbol },
                                vec![(
                                    symbol,
                                    grow_tree,
                                    matches!(element, Self::NameString),
                                    matches!(element, Self::FieldList),
                                )],
                            )
                        }
                    })
                    .collect();
                let (lets, elements): (
                    Vec<TokenStream>,
                    Vec<
                        Vec<(
                            Ident,       // symbol
                            TokenStream, // grow_tree
                            bool,        // is_name_string
                            bool,        // is_field_list
                        )>,
                    >,
                ) = elements.into_iter().unzip();
                let (elements, is_field_list): (
                    Vec<(
                        Ident,       // symbol
                        TokenStream, // grow_tree
                        bool,        // is_name_string
                    )>,
                    Vec<
                        bool, // is_field_list
                    >,
                ) = elements
                    .into_iter()
                    .flatten()
                    .map(|(symbol, grow_tree, is_name_string, is_field_list)| {
                        ((symbol, grow_tree, is_name_string), is_field_list)
                    })
                    .unzip();
                let has_field_list: bool = is_field_list.contains(&true);
                let name_string: Option<(
                    usize, // index
                    Ident, // symbol
                )> = (!has_field_list)
                    .then_some(
                        elements
                            .iter()
                            .enumerate()
                            .filter_map(|(index, (symbol, _, is_name_string))| {
                                is_name_string.then_some((index, symbol.clone()))
                            })
                            .max_by_key(|(index, _)| *index),
                    )
                    .flatten();
                let grow_trees: Vec<TokenStream> = elements
                    .into_iter()
                    .map(|(_, grow_tree, _)| grow_tree)
                    .collect();
                let grow_trees: TokenStream = if let Some((name_string_index, name_string)) =
                    name_string
                {
                    let (until_name_string, after_name_string): (&[TokenStream], &[TokenStream]) =
                        grow_trees.split_at(name_string_index + 1);
                    let object: String = name.as_ref().unwrap().to_string();
                    let (prefix, object): (&str, &str) = object.split_at(3);
                    assert!(prefix == "Def");
                    let object: Ident = Ident::new(object, Span::call_site());
                    let object: TokenStream = if has_arguments {
                        quote! {
                            #object{ number_of_arguments: self.number_of_arguments() }
                        }
                    } else if has_original_path {
                        quote! {
                            #object{ original_path: self.original_path() }
                        }
                    } else {
                        quote! {
                            #object
                        }
                    };
                    quote! {
                        #(#until_name_string)*
                        {
                            let #name_string: tree::Path = #name_string.into();
                            let current: &tree::Path = &(current.clone() / #name_string);
                            tree.add(current.clone(), tree::Object::#object);
                            #(#after_name_string)*
                        }
                    }
                } else {
                    quote! {
                        #(#grow_trees)*
                    }
                };
                quote! {
                    let #name(#(#lets),*) = #ident;
                    #grow_trees
                }
            }
            Self::Vec(component) => {
                let symbol: Ident = Ident::new("symbol", Span::call_site());
                let grow_tree: TokenStream =
                    component.grow_tree(&symbol, has_arguments, has_original_path);
                quote! {
                    for #symbol in #ident {
                        #grow_tree
                    }
                }
            }
        }
    }

    fn parse_detail(&self, ident: &Ident) -> TokenStream {
        match self {
            Self::Array { unit, .. } => {
                let symbol: Ident = Ident::new("symbol", Span::call_site());
                let parse_detail: TokenStream = unit.parse_detail(&symbol);
                quote! {
                    for #symbol in #ident {
                        #parse_detail
                    }
                }
            }
            Self::Box(component) => component.parse_detail(&ident),
            Self::Enum(variants) => {
                let parse_details: Vec<TokenStream> = variants
                    .iter()
                    .map(|variant| {
                        if let Self::Tuple { name, elements } = variant {
                            let (symbols, parse_details): (Vec<Ident>, Vec<TokenStream>) = elements
                                .iter()
                                .enumerate()
                                .map(|(index, element)| {
                                    let symbol: Ident =
                                        Ident::new(&format!("symbol{}", index), Span::call_site());
                                    let parse_detail: TokenStream = element.parse_detail(&symbol);
                                    (symbol, parse_detail)
                                })
                                .unzip();
                            quote! {
                                Self::#name(#(#symbols),*) => { #(#parse_details)* }
                            }
                        } else {
                            panic!();
                        }
                    })
                    .collect();
                quote! {
                    match #ident {
                        #(#parse_details)*
                    }
                }
            }
            Self::FieldList | Self::NameString | Self::PkgLength | Self::Terminal { .. } => {
                quote! {}
            }
            Self::Option(component) => {
                let symbol: Ident = Ident::new("symbol", Span::call_site());
                let parse_detail: TokenStream = component.parse_detail(&symbol);
                quote! {
                    if let Some(#symbol) = #ident {
                        #parse_detail
                    }
                }
            }
            Self::Part(_) => quote! {
                #ident.parse_detail(tree, current);
            },
            Self::Tuple { name, elements } => {
                let elements: Vec<(
                    TokenStream, // let
                    Vec<(
                        Ident,       // symbol
                        TokenStream, // parse_detail
                        bool,        // is_name_string
                        bool,        // is_field_list
                    )>,
                )> = elements
                    .iter()
                    .enumerate()
                    .map(|(element_index, element)| {
                        if let Self::Array { unit, size } = element {
                            let elements: Vec<(
                                Ident,       // symbol
                                TokenStream, // parse_detail
                                bool,        // is_name_string
                                bool,        // is_field_list
                            )> = (0..*size)
                                .map(|array_index| {
                                    let symbol: Ident = Ident::new(
                                        &format!("symbol{}_{}", element_index, array_index),
                                        Span::call_site(),
                                    );
                                    let parse_detail: TokenStream = unit.parse_detail(&symbol);
                                    (
                                        symbol,
                                        parse_detail,
                                        matches!(&**unit, Self::NameString),
                                        matches!(&**unit, Self::FieldList),
                                    )
                                })
                                .collect();
                            let symbols: Vec<&Ident> =
                                elements.iter().map(|(symbol, ..)| symbol).collect();
                            (quote! { [#(#symbols),*] }, elements)
                        } else {
                            let symbol: Ident =
                                Ident::new(&format!("symbol{}", element_index), Span::call_site());
                            let parse_detail: TokenStream = element.parse_detail(&symbol);
                            (
                                quote! { #symbol },
                                vec![(
                                    symbol,
                                    parse_detail,
                                    matches!(element, Self::NameString),
                                    matches!(element, Self::FieldList),
                                )],
                            )
                        }
                    })
                    .collect();
                let (lets, elements): (
                    Vec<TokenStream>,
                    Vec<
                        Vec<(
                            Ident,       // symbol
                            TokenStream, // parse_detail
                            bool,        // is_name_string
                            bool,        // is_field_list
                        )>,
                    >,
                ) = elements.into_iter().unzip();
                let (elements, is_field_list): (
                    Vec<(
                        Ident,       // symbol
                        TokenStream, // parase_detail
                        bool,        // is_name_string
                    )>,
                    Vec<
                        bool, // is_field_list
                    >,
                ) = elements
                    .into_iter()
                    .flatten()
                    .map(|(symbol, parse_detail, is_name_string, is_field_list)| {
                        ((symbol, parse_detail, is_name_string), is_field_list)
                    })
                    .unzip();
                let has_field_list: bool = is_field_list.contains(&true);
                let name_string: Option<(
                    usize, // index
                    Ident, // symbol
                )> = (!has_field_list)
                    .then_some(
                        elements
                            .iter()
                            .enumerate()
                            .filter_map(|(index, (symbol, _, is_name_string))| {
                                is_name_string.then_some((index, symbol.clone()))
                            })
                            .max_by_key(|(index, _)| *index),
                    )
                    .flatten();
                let parse_details: Vec<TokenStream> = elements
                    .into_iter()
                    .map(|(_, parse_detail, _)| parse_detail)
                    .collect();
                let parse_details: TokenStream = if let Some((name_string_index, name_string)) =
                    name_string
                {
                    let (until_name_string, after_name_string): (&[TokenStream], &[TokenStream]) =
                        parse_details.split_at(name_string_index + 1);
                    quote! {
                        #(#until_name_string)*
                        {
                            let #name_string: NameString = #name_string.clone();
                            let #name_string: tree::Path = (&#name_string).into();
                            let current: tree::Path = current.clone() / #name_string;
                            let current: &tree::Path = &current;
                            #(#after_name_string)*
                        }
                    }
                } else {
                    quote! {
                        #(#parse_details)*
                    }
                };
                quote! {
                    let #name(#(#lets),*) = #ident;
                    #parse_details
                }
            }
            Self::Vec(component) => {
                let symbol: Ident = Ident::new("symbol", Span::call_site());
                let parse_detail: TokenStream = component.parse_detail(&symbol);
                quote! {
                    for #symbol in #ident {
                        #parse_detail
                    }
                }
            }
        }
    }

    fn parse_overview(&self) -> TokenStream {
        match self {
            Self::Array { unit, size } => {
                let value: TokenStream = unit.parse_overview();
                quote! {
                    {
                        let mut symbols = Vec::new();
                        let mut bytes: &[u8] = bytes;
                        for _ in 0..#size {
                            if let Some((symbol, remaining_bytes)) = #value {
                                symbols.push(symbol);
                                bytes = remaining_bytes;
                            }
                        }
                        symbols
                            .try_into()
                            .ok()
                            .map(|symbols| (symbols, bytes))
                    }
                }
            }
            Self::Box(component) => {
                let value: TokenStream = component.parse_overview();
                quote! {
                    #value.map(|(symbol, bytes)| (Box::new(symbol), bytes))
                }
            }
            Self::Enum(variants) => {
                let variants: Vec<TokenStream> = variants
                    .iter()
                    .map(|variant| {
                        if let Self::Tuple { name, elements } = variant {
                            let (lets, symbols): (Vec<TokenStream>, Vec<Ident>) = elements
                                .iter()
                                .enumerate()
                                .map(|(index, element)| {
                                    let symbol: Ident =
                                        Ident::new(&format!("symbol{}", index), Span::call_site());
                                    let element_value: TokenStream = element.parse_overview();
                                    let let_statement: TokenStream = quote! {
                                        let Some((#symbol, bytes)) = #element_value
                                    };
                                    (let_statement, symbol)
                                })
                                .unzip();
                            quote! {
                                if #(#lets)&&* {
                                    Some((Self::#name(#(#symbols),*), bytes))
                                }
                            }
                        } else {
                            panic!();
                        }
                    })
                    .collect();
                quote! {
                    #(#variants)else* else { None }
                }
            }
            Self::FieldList => quote! { FieldList::parse_overview(bytes, read_all) },
            Self::NameString => quote! { NameString::parse_overview(bytes, read_all) },
            Self::Option(component) => {
                let value: TokenStream = component.parse_overview();
                quote! {
                    Some(if let Some((symbol, bytes)) = #value {
                        (Some(symbol), bytes)
                    } else {
                        (None, bytes)
                    })
                }
            }
            Self::Part(ident) => quote! { #ident::parse_overview(bytes, read_all) },
            Self::PkgLength => quote! { PkgLength::parse_overview(bytes, read_all) },
            Self::Terminal { inner, values } => {
                let inner: Option<String> = inner.as_ref().map(ToString::to_string);
                let result: TokenStream = match inner.as_deref() {
                    None => quote! { Self },
                    Some("u8") => quote! { Self(*byte) },
                    Some("char") => quote! { Self(*byte as char) },
                    _ => panic!(),
                };
                let values: Vec<u8> = values.iter().copied().collect();
                quote! {
                    bytes
                        .split_first()
                        .and_then(|(byte, remaining_bytes)| matches!(byte, #(#values)|*).then_some((#result, remaining_bytes)))
                }
            }
            Self::Tuple { name, elements } => {
                let (last_element, elements): (&Self, &[Self]) = elements.split_last().unwrap();
                let (mut lets, (mut symbols, element_is_pkg_length)): (
                    Vec<TokenStream>,
                    (Vec<Ident>, Vec<bool>),
                ) = elements
                    .iter()
                    .enumerate()
                    .map(|(index, element)| {
                        let symbol: Ident =
                            Ident::new(&format!("symbol{}", index), Span::call_site());
                        let element_value: TokenStream = element.parse_overview();
                        let (let_statement, element_is_pkg_length): (TokenStream, bool) =
                            match element {
                                Self::PkgLength => (
                                    quote! {
                                        let Some((#symbol, bytes, remaining_bytes)) = #element_value
                                    },
                                    true,
                                ),
                                _ => (
                                    quote! {
                                        let Some((#symbol, bytes)) = #element_value
                                    },
                                    false,
                                ),
                            };
                        (let_statement, (symbol, element_is_pkg_length))
                    })
                    .unzip();
                let contains_pkg_length: bool = element_is_pkg_length
                    .into_iter()
                    .any(|element_is_pkg_length| element_is_pkg_length);
                let last_symbol: Ident =
                    Ident::new(&format!("symbol{}", elements.len()), Span::call_site());
                let last_value: TokenStream = last_element.parse_overview();
                let read_all: TokenStream = if contains_pkg_length {
                    quote! { true }
                } else {
                    quote! { read_all }
                };
                let last_let: TokenStream = quote! {
                    let read_all = #read_all && let Some((#last_symbol, bytes)) = #last_value
                };
                lets.push(last_let);
                symbols.push(last_symbol);
                let bytes: Ident = Ident::new(
                    if contains_pkg_length {
                        "remaining_bytes"
                    } else {
                        "bytes"
                    },
                    Span::call_site(),
                );
                quote! {
                    if #(#lets)&&* {
                        Some((#name(#(#symbols),*), #bytes))
                    } else {
                        None
                    }
                }
            }
            Self::Vec(component) => {
                let value: TokenStream = component.parse_overview();
                quote! {
                    {
                        let mut symbols = Vec::new();
                        let mut bytes: &[u8] = bytes;
                        while let Some((symbol, remaining_bytes)) = {
                            let read_all: bool = false;
                            #value
                        } {
                            symbols.push(symbol);
                            bytes = remaining_bytes;
                        }
                        assert!(!read_all || bytes.is_empty(), "bytes = {:#x?}", bytes);
                        Some((symbols, bytes))
                    }
                }
            }
        }
    }

    fn parse_procedure(&self) -> TokenStream {
        match self {
            Self::Array { unit, size } => {
                let value: TokenStream = unit.parse_procedure();
                quote! {
                    {
                        let mut symbols = Vec::new();
                        let mut bytes: &[u8] = bytes;
                        for _ in 0..#size {
                            if let Some((symbol, remaining_bytes)) = #value {
                                symbols.push(symbol);
                                bytes = remaining_bytes;
                            }
                        }
                        symbols
                            .try_into()
                            .ok()
                            .map(|symbols| (symbols, bytes))
                    }
                }
            }
            Self::Box(component) => {
                let value: TokenStream = component.parse_procedure();
                quote! {
                    #value.map(|(symbol, bytes)| (Box::new(symbol), bytes))
                }
            }
            Self::Enum(variants) => {
                let variants: Vec<TokenStream> = variants
                    .iter()
                    .map(|variant| {
                        if let Self::Tuple { name, elements } = variant {
                            let (lets, symbols): (Vec<TokenStream>, Vec<Ident>) = elements
                                .iter()
                                .enumerate()
                                .map(|(index, element)| {
                                    let symbol: Ident =
                                        Ident::new(&format!("symbol{}", index), Span::call_site());
                                    let element_value: TokenStream = element.parse_procedure();
                                    let let_statement: TokenStream = quote! {
                                        let Some((#symbol, bytes)) = #element_value
                                    };
                                    (let_statement, symbol)
                                })
                                .unzip();
                            quote! {
                                if #(#lets)&&* {
                                    Some((Self::#name(#(#symbols),*), bytes))
                                }
                            }
                        } else {
                            panic!();
                        }
                    })
                    .collect();
                quote! {
                    #(#variants)else* else { None }
                }
            }
            Self::FieldList => {
                quote! { FieldList::parse_procedure(bytes, read_all, tree, current) }
            }
            Self::NameString => {
                quote! { NameString::parse_procedure(bytes, read_all, tree, current) }
            }
            Self::Option(component) => {
                let value: TokenStream = component.parse_procedure();
                quote! {
                    Some(if let Some((symbol, bytes)) = #value {
                        (Some(symbol), bytes)
                    } else {
                        (None, bytes)
                    })
                }
            }
            Self::Part(ident) => quote! { #ident::parse_procedure(bytes, read_all, tree, current) },
            Self::PkgLength => {
                quote! { PkgLength::parse_procedure(bytes, read_all, tree, current) }
            }
            Self::Terminal { inner, values } => {
                let inner: Option<String> = inner.as_ref().map(ToString::to_string);
                let result: TokenStream = match inner.as_deref() {
                    None => quote! { Self },
                    Some("u8") => quote! { Self(*byte) },
                    Some("char") => quote! { Self(*byte as char) },
                    _ => panic!(),
                };
                let values: Vec<u8> = values.iter().copied().collect();
                quote! {
                    bytes
                        .split_first()
                        .and_then(|(byte, remaining_bytes)| matches!(byte, #(#values)|*).then_some((#result, remaining_bytes)))
                }
            }
            Self::Tuple { name, elements } => {
                let (last_element, elements): (&Self, &[Self]) = elements.split_last().unwrap();
                let (mut lets, (mut symbols, element_is_pkg_length)): (
                    Vec<TokenStream>,
                    (Vec<Ident>, Vec<bool>),
                ) = elements
                    .iter()
                    .enumerate()
                    .map(|(index, element)| {
                        let symbol: Ident =
                            Ident::new(&format!("symbol{}", index), Span::call_site());
                        let element_value: TokenStream = element.parse_procedure();
                        let (let_statement, element_is_pkg_length): (TokenStream, bool) =
                            match element {
                                Self::PkgLength => (
                                    quote! {
                                        let Some((#symbol, bytes, remaining_bytes)) = #element_value
                                    },
                                    true,
                                ),
                                _ => (
                                    quote! {
                                        let Some((#symbol, bytes)) = #element_value
                                    },
                                    false,
                                ),
                            };
                        (let_statement, (symbol, element_is_pkg_length))
                    })
                    .unzip();
                let contains_pkg_length: bool = element_is_pkg_length
                    .into_iter()
                    .any(|element_is_pkg_length| element_is_pkg_length);
                let last_symbol: Ident =
                    Ident::new(&format!("symbol{}", elements.len()), Span::call_site());
                let last_value: TokenStream = last_element.parse_procedure();
                let read_all: TokenStream = if contains_pkg_length {
                    quote! { true }
                } else {
                    quote! { read_all }
                };
                let last_let: TokenStream = quote! {
                    let read_all = #read_all && let Some((#last_symbol, bytes)) = #last_value
                };
                lets.push(last_let);
                symbols.push(last_symbol);
                let bytes: Ident = Ident::new(
                    if contains_pkg_length {
                        "remaining_bytes"
                    } else {
                        "bytes"
                    },
                    Span::call_site(),
                );
                quote! {
                    if #(#lets)&&* {
                        Some((#name(#(#symbols),*), #bytes))
                    } else {
                        None
                    }
                }
            }
            Self::Vec(component) => {
                let value: TokenStream = component.parse_procedure();
                quote! {
                    {
                        let mut symbols = Vec::new();
                        let mut bytes: &[u8] = bytes;
                        while let Some((symbol, remaining_bytes)) = {
                            let read_all: bool = false;
                            #value
                        } {
                            symbols.push(symbol);
                            bytes = remaining_bytes;
                        }
                        assert!(!read_all || bytes.is_empty(), "bytes = {:#x?}", bytes);
                        Some((symbols, bytes))
                    }
                }
            }
        }
    }
}

impl From<DeriveInput> for Component {
    fn from(
        DeriveInput {
            attrs,
            vis: _,
            ident,
            generics: _,
            data,
        }: DeriveInput,
    ) -> Self {
        let values: Option<HashSet<u8>> = attrs.into_iter().find_map(|attribute| {
            if let Attribute {
                pound_token: _,
                style: _,
                bracket_token: _,
                meta:
                    Meta::List(
                        ref meta_list @ MetaList {
                            ref path,
                            delimiter: _,
                            tokens: _,
                        },
                    ),
            } = attribute
                && path.is_ident("value")
                && let Ok(expr) = meta_list.parse_args()
            {
                match expr {
                    Expr::Lit(ExprLit {
                        attrs: _,
                        lit: Lit::Char(ref lit_char),
                    }) => Some(HashSet::from([lit_char.value() as u8])),
                    Expr::Lit(ExprLit {
                        attrs: _,
                        lit: Lit::Int(ref lit_int),
                    }) => Some(HashSet::from([lit_int.base10_parse().unwrap()])),
                    Expr::Range(ExprRange {
                        attrs: _,
                        start,
                        limits,
                        end,
                    }) => Some(
                        (u8::MIN..=u8::MAX)
                            .filter(|value| {
                                start.as_ref().is_none_or(|start| {
                                    let start: u8 = match **start {
                                        Expr::Lit(ExprLit { attrs: _, ref lit }) => match lit {
                                            Lit::Char(lit_char) => lit_char.value() as u8,
                                            Lit::Int(lit_int) => {
                                                lit_int.base10_parse::<u8>().unwrap()
                                            }
                                            _ => panic!(),
                                        },
                                        _ => panic!(),
                                    };
                                    start <= *value
                                }) && end.as_ref().is_none_or(|end| {
                                    let end: u8 = match **end {
                                        Expr::Lit(ExprLit { attrs: _, ref lit }) => match lit {
                                            Lit::Char(lit_char) => lit_char.value() as u8,
                                            Lit::Int(lit_int) => lit_int.base10_parse().unwrap(),
                                            _ => panic!(),
                                        },
                                        _ => panic!(),
                                    };
                                    match limits {
                                        RangeLimits::HalfOpen(_) => *value < end,
                                        RangeLimits::Closed(_) => *value <= end,
                                    }
                                })
                            })
                            .collect(),
                    ),
                    _ => None,
                }
            } else {
                None
            }
        });
        match data {
            Data::Struct(DataStruct {
                struct_token: _,
                fields,
                semi_token: _,
            }) => match fields {
                Fields::Unnamed(FieldsUnnamed {
                    paren_token: _,
                    unnamed,
                }) => {
                    if let Some(values) = values {
                        let inner: Option<Ident> = match unnamed.iter().next().unwrap().ty {
                            Type::Path(TypePath {
                                attrs: _,
                                qself: _,
                                ref path,
                            }) => Some(path.get_ident().unwrap().clone()),
                            _ => panic!(),
                        };
                        Self::Terminal { inner, values }
                    } else {
                        Self::Tuple {
                            name: Some(ident.clone()),
                            elements: unnamed.into_iter().map(|field| field.ty.into()).collect(),
                        }
                    }
                }
                Fields::Unit => {
                    if let Some(values) = values {
                        Self::Terminal {
                            inner: None,
                            values,
                        }
                    } else {
                        Self::Part(ident)
                    }
                }
                _ => panic!(),
            },
            Data::Enum(DataEnum {
                enum_token: _,
                brace_token: _,
                variants,
            }) => Self::Enum(variants.into_iter().map(Into::into).collect()),
            _ => panic!(),
        }
    }
}

impl From<Type> for Component {
    fn from(ty: Type) -> Self {
        match ty {
            Type::Array(TypeArray {
                attrs: _,
                bracket_token: _,
                elem,
                semi_token: _,
                len:
                    Expr::Lit(ExprLit {
                        attrs: _,
                        lit: Lit::Int(lit_int),
                    }),
            }) => Self::Array {
                unit: Box::map(elem, Into::into),
                size: lit_int.base10_parse().unwrap(),
            },
            Type::Path(TypePath {
                attrs: _,
                qself: _,
                path:
                    Path {
                        leading_colon: _,
                        mut segments,
                    },
            }) => {
                let PathSegment { ident, arguments } = segments.pop().unwrap();
                assert!(segments.is_empty());
                match ident.to_string().as_str() {
                    ident @ ("Box" | "Option" | "Vec") => match arguments {
                        PathArguments::AngleBracketed(AngleBracketedGenericArguments {
                            colon2_token: _,
                            lt_token: _,
                            mut args,
                            gt_token: _,
                        }) => {
                            if let GenericArgument::Type(ty) = args.pop().unwrap() {
                                assert!(args.is_empty());
                                let component: Box<Self> = Box::new(ty.into());
                                match ident {
                                    "Box" => Self::Box(component),
                                    "Option" => Self::Option(component),
                                    "Vec" => Self::Vec(component),
                                    _ => panic!("Unknown wrapper"),
                                }
                            } else {
                                panic!("Unknown generic argument");
                            }
                        }
                        _ => panic!("Unknown arguments"),
                    },
                    "FieldList" => Self::FieldList,
                    "NameString" => Self::NameString,
                    "PkgLength" => Self::PkgLength,
                    _ => Self::Part(ident),
                }
            }
            Type::Tuple(TypeTuple {
                attrs: _,
                paren_token: _,
                elems,
            }) => Self::Tuple {
                name: None,
                elements: elems.into_iter().map(Into::into).collect(),
            },
            _ => panic!("Unknown type"),
        }
    }
}

impl From<Variant> for Component {
    fn from(
        Variant {
            attrs: _,
            ident,
            fields,
            discriminant: _,
        }: Variant,
    ) -> Self {
        if let Fields::Unnamed(FieldsUnnamed {
            paren_token: _,
            unnamed,
        }) = fields
        {
            Self::Tuple {
                name: Some(ident),
                elements: unnamed.into_iter().map(|field| field.ty.into()).collect(),
            }
        } else {
            panic!("Unknwon variant");
        }
    }
}
