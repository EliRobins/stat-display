#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
pub enum WorkspaceState {
    Active,
    InactiveWithWindows,
    InactiveEmpty,
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
pub struct Rectangle {
    pub top_left: (usize, usize),
    pub bottom_right: (usize, usize),
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
pub struct Color(pub u32);

pub type Pixels = *mut [*mut [u32]];
