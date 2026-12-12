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

impl From<&NameSeg> for Hop {
    fn from(name_seg: &NameSeg) -> Self {
        Self::Child(name_seg.to_string())
    }
}

impl From<&ParentPrefixChar> for Hop {
    fn from(_: &ParentPrefixChar) -> Self {
        Self::Parent
    }
}

impl From<&RootChar> for Hop {
    fn from(_: &RootChar) -> Self {
        Self::Root
    }
}

struct Node {
    name: String,
    children: Vec<Self>,
}

struct Path(Vec<Hop>);
