use {
    super::language::NameString,
    alloc::{collections::vec_deque::VecDeque, string::String, vec::Vec},
    core::ops::Div,
};

#[derive(Clone)]
pub enum Hop {
    Root,
    Parent,
    Child(String),
}

#[derive(Default)]
pub struct Node {
    name: String,
    children: Vec<Self>,
}

impl Node {
    pub fn add(&mut self, mut path: Path) {
        if let Some(hop) = path.0.pop_front() {
            match hop {
                Hop::Root => self.add(path),
                Hop::Parent => panic!(),
                Hop::Child(name) => {
                    if let Some(child) = self.children.iter_mut().find(|child| child.name == name) {
                        child.add(path);
                    } else {
                        let mut child: Self = Self {
                            name,
                            children: Vec::default(),
                        };
                        child.add(path);
                        self.children.push(child);
                    }
                }
            }
        }
    }
}

#[derive(Clone, Default)]
struct Path(VecDeque<Hop>);

impl Path {
    fn normalize(self) -> Self {
        let mut hops: VecDeque<Hop> = VecDeque::default();
        for hop in self.0.into_iter() {
            match hop {
                Hop::Root => {
                    hops.clear();
                    hops.push_back(hop)
                }
                Hop::Parent => match hops.back() {
                    None | Some(Hop::Parent) => hops.push_back(hop),
                    Some(Hop::Root) => panic!(),
                    Some(Hop::Child(_)) => {
                        hops.pop_back();
                    }
                },
                Hop::Child(_) => hops.push_back(hop),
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
