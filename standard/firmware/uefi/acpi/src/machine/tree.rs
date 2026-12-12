use {
    super::language::{NameSeg, ParentPrefixChar, RootChar},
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
