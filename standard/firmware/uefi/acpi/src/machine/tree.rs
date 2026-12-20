use {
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

#[derive(Debug, Default)]
pub struct Node {
    name: String,
    object: Object,
    children: Vec<Self>,
}

impl Node {
    pub fn add(&mut self, mut path: Path, object: Object) {
        if let Some(hop) = path.0.pop_front() {
            match hop {
                Hop::Root => self.add(path, object),
                Hop::Parent => panic!(),
                Hop::Child(name) => {
                    if let Some(child) = self.children.iter_mut().find(|child| child.name == name) {
                        child.add(path, object);
                    } else {
                        let mut child: Self = Self {
                            name,
                            object: object.clone(),
                            children: Vec::default(),
                        };
                        child.add(path, object);
                        self.children.push(child);
                    }
                }
            }
        }
    }

    pub fn number_of_arguments_from_relative_path(
        &self,
        mut current: Path,
        relative: Path,
    ) -> usize {
        match self.number_of_arguments_from_absolute_path(current.clone() / relative.clone()) {
            SearchResult::Err => {
                if let Some(_) = current.0.pop_back() {
                    self.number_of_arguments_from_relative_path(current, relative)
                } else {
                    panic!("relative = {}", relative)
                }
            }
            SearchResult::NumberOfArguments(number_of_arguments) => number_of_arguments,
            SearchResult::OriginalPath { current, relative } => {
                self.number_of_arguments_from_relative_path(current, relative)
            }
        }
    }

    fn number_of_arguments_from_absolute_path(&self, mut absolute: Path) -> SearchResult {
        if let Some(hop) = absolute.0.pop_front() {
            match hop {
                Hop::Root => self.number_of_arguments_from_absolute_path(absolute),
                Hop::Parent => panic!(),
                Hop::Child(hop) => self
                    .children
                    .iter()
                    .find(|child| child.name == hop)
                    .map(|child| {
                        let mut search_result: SearchResult =
                            child.number_of_arguments_from_absolute_path(absolute);
                        if let SearchResult::OriginalPath {
                            ref mut current,
                            relative: _,
                        } = search_result
                        {
                            current.0.push_front(Hop::Child(hop));
                        }
                        search_result
                    })
                    .unwrap_or_default(),
            }
        } else {
            match self.object {
                Object::Alias { ref original_path } => SearchResult::OriginalPath {
                    current: Path::default(),
                    relative: original_path.clone(),
                },
                Object::External {
                    number_of_arguments,
                } => SearchResult::NumberOfArguments(number_of_arguments),
                Object::Method {
                    number_of_arguments,
                } => SearchResult::NumberOfArguments(number_of_arguments),
                _ => SearchResult::NumberOfArguments(0),
            }
        }
    }
}

#[derive(Clone, Default)]
pub struct Path(VecDeque<Hop>);

impl Path {
    pub fn is_empty(&self) -> bool {
        let Self(hops) = self;
        hops.is_empty()
    }

    fn normalize(self) -> Self {
        let mut hops: VecDeque<Hop> = VecDeque::default();
        for hop in self.0 {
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

impl Debug for Path {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{:#x?}", self.to_string())
    }
}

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

impl Div for Path {
    type Output = Self;

    fn div(self, Self(hops): Self) -> Self::Output {
        Self(self.0.into_iter().chain(hops.into_iter()).collect()).normalize()
    }
}

impl<T> From<T> for Path
where
    T: Into<Vec<Hop>>,
{
    fn from(path: T) -> Self {
        let path: Vec<Hop> = path.into();
        Self(path.into())
    }
}

#[derive(Clone, Debug, Default)]
pub enum Object {
    Alias {
        original_path: Path,
    },
    CreateBitField,
    CreateByteField,
    CreateDWordField,
    CreateField,
    CreateQWordField,
    CreateWordField,
    DataRegion,
    Device,
    Event,
    External {
        number_of_arguments: usize,
    },
    Load,
    Method {
        number_of_arguments: usize,
    },
    Mutex,
    Name,
    NamedField,
    OpRegion,
    PowerRes,
    Processor,
    #[default]
    Scope,
    ThermalZone,
}

#[derive(Default)]
enum SearchResult {
    #[default]
    Err,
    NumberOfArguments(usize),
    OriginalPath {
        current: Path,
        relative: Path,
    },
}
