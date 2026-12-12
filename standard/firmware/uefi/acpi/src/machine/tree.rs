use {
    super::language::{NameSeg, ParentPrefixChar, PrefixPath, RootChar},
    alloc::{
        string::{String, ToString},
        vec,
        vec::Vec,
    },
};

enum Hop {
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

impl From<&PrefixPath> for Path {
    fn from(prefix_path: &PrefixPath) -> Self {
        Self(
            prefix_path
                .parent_prefix_chars()
                .iter()
                .map(Into::into)
                .collect(),
        )
    }
}

impl<T> From<T> for Path
where
    T: Into<Hop>,
{
    fn from(hop: T) -> Self {
        Self(vec![hop.into()])
    }
}
