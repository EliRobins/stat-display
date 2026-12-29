#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
pub enum WorkspaceState {
    Active,
    Inactive,
    Empty,
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
pub struct Rectangle {
    pub top_left: (usize, usize),
    pub bottom_right: (usize, usize),
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
pub struct Padding {
    pub top: usize,
    pub bottom: usize,
    pub left: usize,
    pub right: usize,
}
