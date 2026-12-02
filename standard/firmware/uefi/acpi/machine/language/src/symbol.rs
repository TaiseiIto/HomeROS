use {
    proc_macro2::{Span, TokenStream},
    quote::quote,
    syn::{
        AngleBracketedGenericArguments, Attribute, Data, DataEnum, DataStruct, DeriveInput, Expr,
        ExprLit, Fields, FieldsUnnamed, GenericArgument, Ident, Lit, Meta, MetaNameValue, Path,
        PathArguments, PathSegment, Type, TypeArray, TypePath, TypeTuple, Variant,
    },
};

pub struct Symbol {
    name: Ident,
    definition: Component,
}

impl From<DeriveInput> for Symbol {
    fn from(derive_input: DeriveInput) -> Self {
        Self {
            name: derive_input.ident.clone(),
            definition: derive_input.into(),
        }
    }
}

impl From<Symbol> for TokenStream {
    fn from(symbol: Symbol) -> Self {
        quote! {}
    }
}

pub enum Component {
    Array {
        unit: Box<Component>,
        size: Expr,
    },
    Box(Box<Component>),
    Enum(Vec<Component>),
    Option(Box<Component>),
    Part(Ident),
    Terminal(u8),
    Tuple {
        name: Option<Ident>,
        elements: Vec<Component>,
    },
    Vec(Box<Component>),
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
        attrs
            .into_iter()
            .find_map(|attribute| {
                if let Attribute {
                    pound_token: _,
                    style: _,
                    bracket_token: _,
                    meta:
                        Meta::NameValue(MetaNameValue {
                            path,
                            eq_token: _,
                            value:
                                Expr::Lit(ExprLit {
                                    attrs: _,
                                    lit: Lit::Byte(lit_byte),
                                }),
                        }),
                } = attribute
                    && path.is_ident("terminal")
                {
                    Some(Self::Terminal(lit_byte.value()))
                } else {
                    None
                }
            })
            .unwrap_or_else(|| match data {
                Data::Struct(DataStruct {
                    struct_token: _,
                    fields,
                    semi_token: _,
                }) => match fields {
                    Fields::Unnamed(FieldsUnnamed {
                        paren_token: _,
                        unnamed,
                    }) => Self::Tuple {
                        name: Some(ident.clone()),
                        elements: unnamed.into_iter().map(|field| field.ty.into()).collect(),
                    },
                    Fields::Unit => Self::Part(ident),
                    fields => panic!("Unknown fields={:#x?}", fields),
                },
                Data::Enum(DataEnum {
                    enum_token: _,
                    brace_token: _,
                    variants,
                }) => Self::Enum(variants.into_iter().map(Into::into).collect()),
                data => panic!("Unknown data={:#x?}", data),
            })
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
                len,
            }) => Self::Array {
                unit: Box::map(elem, Into::into),
                size: len,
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
