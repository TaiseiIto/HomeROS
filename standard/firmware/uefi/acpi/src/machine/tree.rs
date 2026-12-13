use {
    super::language::NameString,
    alloc::{
        collections::vec_deque::VecDeque,
        format,
        string::{String, ToString},
        vec::Vec,
    },
    core::{
        fmt::{Debug, Display, Formatter, Result},
        iter::once,
        ops::Div,
    },
};

#[derive(Clone)]
pub enum Hop {
    Root,
    Parent,
    Child(String),
}

impl Debug for Hop {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{:#x?}", self.to_string())
    }
}

impl Display for Hop {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter.write_str(match self {
            Self::Root => "\\",
            Self::Parent => "^",
            Self::Child(name) => name,
        })
    }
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

impl Display for Path {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter.write_str(
            self.0
                .iter()
                .zip(self.0.iter().skip(1).map(Some).chain(once(None)))
                .map(|(hop, next)| match hop {
                    Hop::Root => "\\".to_string(),
                    Hop::Parent => "^".to_string(),
                    Hop::Child(name) => {
                        if let Some(Hop::Child(_)) = next {
                            format!("{}.", name)
                        } else {
                            name.to_string()
                        }
                    }
                })
                .collect::<Vec<String>>()
                .concat()
                .as_str(),
        )
    }
}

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
