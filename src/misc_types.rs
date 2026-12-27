#[derive(Hash, PartialEq, Eq, Debug)]
pub struct Pixels<'a> {
    buffer: &'a mut [u32],
    width: usize,
    height: usize,
}

impl<'a> Pixels<'a> {
    pub fn new(buffer: &'a mut [u32], width: usize, height: usize) -> Self {
        Self {
            buffer,
            width,
            height,
        }
    }
    
    pub fn set(&mut self, x: usize, y: usize, Color(value): Color) {
        if x < self.width && y < self.height {
            self.buffer[y * self.width + x] = value;
        }
    }

    pub fn get_width(&self) -> usize {
        self.width
    }

    pub fn get_height(&self) -> usize {
        self.height
    }
}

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

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
pub struct Color(u32);

const fn lerp(x: u8, y: u8, t: f32) -> u8 {
    (x as f32 * (1.0 - t) + y as f32 * t) as u8
}

impl Color {
    pub const fn new(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        let alpha_component = (alpha as u32) << 24;
        let red_component = (red as u32) << 16;
        let green_component = (green as u32) << 8;
        let blue_component = blue as u32;
        Self(alpha_component + red_component + green_component + blue_component)
    }

    pub const fn red(self) -> u8 {
        (self.0 >> 16) as u8
    }

    pub const fn green(self) -> u8 {
        (self.0 >> 8) as u8
    }

    pub const fn blue(self) -> u8 {
        self.0 as u8
    }

    pub const fn alpha(self) -> u8 {
        (self.0 >> 24) as u8
    }

    pub const fn lerp_components(x: Self, y: Self, (t_red, t_green, t_blue, t_alpha): (f32, f32, f32, f32)) -> Self {
        let lerped_red = lerp(x.red(), y.red(), t_red);
        let lerped_green = lerp(x.green(), y.green(), t_green);
        let lerped_blue = lerp(x.blue(), y.blue(), t_blue);
        let lerped_alpha = lerp(x.alpha(), y.alpha(), t_alpha);

        Self::new(lerped_red, lerped_green, lerped_blue, lerped_alpha)
    }

    pub const fn lerp(x: Self, y: Self, t: f32) -> Self {
        Self::lerp_components(x, y, (t, t, t, t))
    }
}
