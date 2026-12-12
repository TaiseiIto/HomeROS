use alloc::{string::String, vec::Vec};

struct Node {
    name: String,
    children: Vec<Self>,
}

struct Path(Vec<Hop>);

enum Hop {
    Root,
    Parent,
    Child(String),
}
