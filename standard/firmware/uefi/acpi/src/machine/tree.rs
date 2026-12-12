use {
    super::language::NameString,
    alloc::{
        string::{String, ToString},
        vec,
        vec::Vec,
    },
};

pub enum Hop {
    Root,
    Parent,
    Child(String),
}

struct Node {
    name: String,
    children: Vec<Self>,
}

struct Path(Vec<Hop>);

impl From<&NameString> for Path {
    fn from(name_string: &NameString) -> Self {
        Self(name_string.into())
    }
}
