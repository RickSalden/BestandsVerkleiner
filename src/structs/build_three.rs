pub struct Node {
    pub character: Option<char>,
    pub freq: usize,
    pub left: Option<Box<Node>>,
    pub right: Option<Box<Node>>,
}

impl Node {
    pub fn new(character: Option<char>, freq: usize) -> Node {
        Node {
            character,
            freq,
            left: None,
            right: None,
        }
    }
}
