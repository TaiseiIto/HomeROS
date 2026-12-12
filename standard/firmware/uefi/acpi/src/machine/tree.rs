use {
    super::language::NameString,
    alloc::{
        string::{String, ToString},
        vec,
        vec::Vec,
    },
    core::ops::Div,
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

impl Path {
    fn normalize(self) -> Self {
        let mut hops: Vec<Hop> = Vec::default();
        for hop in self.0.into_iter() {
            match hop {
                Hop::Root => {
                    hops.clear();
                    hops.push(hop)
                }
                Hop::Parent => match hops.last() {
                    None | Some(Hop::Parent) => hops.push(hop),
                    Some(Hop::Root) => panic!(),
                    Some(Hop::Child(_)) => {
                        hops.pop();
                    }
                },
                Hop::Child(_) => hops.push(hop),
            }
        }
        Self(hops)
    }
}

impl Div for Path {
    type Output = Self;

    fn div(self, Self(hops): Self) -> Self::Output {
        Self(self.0.into_iter().chain(hops.into_iter()).collect()).normalize()
    }
}

impl From<&NameString> for Path {
    fn from(name_string: &NameString) -> Self {
        Self(name_string.into())
    }
}
