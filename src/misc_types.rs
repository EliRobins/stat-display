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

fn lerp(x: u8, y: u8, t: f32) -> u8 {
    (f32::from(x) * (1.0 - t) + f32::from(y) * t) as u8
}

impl Color {
    pub const fn new(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        let alpha_component = (alpha as u32) << 24;
        let red_component = (red as u32) << 16;
        let green_component = (green as u32) << 8;
        let blue_component = blue as u32;
        Self(alpha_component + red_component + green_component + blue_component)
    }

    pub const fn red(&self) -> u8 {
        (self.0 >> 16) as u8
    }

    pub const fn green(&self) -> u8 {
        (self.0 >> 8) as u8
    }

    pub const fn blue(&self) -> u8 {
        self.0 as u8
    }

    pub const fn alpha(&self) -> u8 {
        (self.0 >> 24) as u8
    }

    pub fn lerp_components(x: Self, y: Self, (t_red, t_green, t_blue): (f32, f32, f32)) -> Self {
        let lerped_red = lerp(x.red(), y.red(), t_red);
        let lerped_green = lerp(x.green(), y.green(), t_green);
        let lerped_blue = lerp(x.blue(), y.blue(), t_blue);
        let lerped_alpha = lerp(x.alpha(), y.alpha(), 0.5);

        Self::new(lerped_red, lerped_green, lerped_blue, lerped_alpha)
    }
}

pub type Pixels = *mut [*mut [u32]];
