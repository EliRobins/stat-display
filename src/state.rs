use crate::config;
use crate::misc_types::*;
use std::time::Duration;
use fontdue::{Font, FontSettings};

#[derive(Clone, Debug, Hash)]
pub struct FontData(Font);

impl Default for FontData {
    fn default() -> Self {
        let settings = FontSettings::default();
        // TODO: Fix this janky solution because I can't yet be bothered to figure
        // out how to include a constant from the config file
        let font = Font::from_bytes(include_bytes!("../JetBrainsMonoNerdFont-Bold.ttf") as &[u8], settings).expect("Font should be correct");
        Self(font)
    }
}

#[derive(Clone, Debug, Hash, Default)]
pub struct State {
    pub display_width: usize,
    pub display_height: usize,
    pub dt: Duration,
    pub shown: bool,
    pub font_data: FontData,
    pub workspaces: Vec<WorkspaceState>,
    // Storing the string and color instead of the actual value for efficiency
    pub power: (String, Color),
    pub time: (String, Color),
    pub volume: (String, Color),
}

const fn square(x: usize) -> usize {
    x * x
}

const fn square_distance(x1: usize, y1: usize, x2: usize, y2: usize) -> usize {
    square((x2 as isize - x1 as isize).abs() as usize) + square((y2 as isize - y1 as isize).abs() as usize)
}

impl State {
    /// Initializes a new state as shown, with the workspaces field initialized
    /// as a vec of empty workspaces of the correct length
    pub fn new() -> Self {
        let mut new_self = Self::default();
        new_self.shown = true;
        new_self.workspaces.resize_with(config::DISPLAYED_WORKSPACES, || WorkspaceState::InactiveEmpty);
        new_self
    }

    pub fn draw_text(&self, pixels: Pixels, (x_coord, y_coord): (usize, usize), text: &str, text_color: Color, background_color: Color) {
        let font = &self.font_data.0;

        let mut current_x = x_coord;
        for ch in text.chars() {
            let (metrics, bitmap) = font.rasterize_subpixel(ch, config::FONT_SIZE as f32);
            //println!("char: {}", ch);
            //println!("metrics.width: {}, metrics.height: {}", metrics.width, metrics.height);
            //println!("metrics.xmin: {}, metrics.ymin: {}", metrics.xmin, metrics.ymin);
            //println!("bounds.width: {}, bounds.height: {}", metrics.bounds.width, metrics.bounds.height);
            //println!("bounds.xmin: {}, bounds.ymin: {}", metrics.bounds.xmin, metrics.bounds.ymin);
            //println!("bitmap.len: {}", bitmap.len());
            //println!();

            for i in 0 .. bitmap.len() / 3 {
                let x = i % metrics.width;
                let y = i / metrics.width;

                let red_overlap   : f32 = bitmap[i * 3 + 0] as f32 / 255.0;
                let green_overlap : f32 = bitmap[i * 3 + 1] as f32 / 255.0;
                let blue_overlap  : f32 = bitmap[i * 3 + 2] as f32 / 255.0;

                let Color(color) = Color::lerp_components(background_color, text_color, (red_overlap, green_overlap, blue_overlap));

                let pixel_x = current_x + x;
                let pixel_y = (y_coord + y) as i32 - metrics.ymin + config::FONT_SIZE as i32 - metrics.height as i32;

                unsafe {
                    (*(*pixels)[pixel_y as usize])[pixel_x as usize] = color;
                }
            }

            current_x += metrics.width + config::LETTER_SPACING;
        }
    }

    /// This draws a rectangle in a certain color
    pub fn draw_rect(&self, pixels: Pixels, rect: Rectangle, Color(color): Color) {
        for y in rect.top_left.1..rect.bottom_right.1 {
            for x in rect.top_left.0..rect.bottom_right.0 {
                unsafe { (*(*pixels)[y])[x] = color; }
            }
        }
    }

    /// This draws the inital border around the edges of the display (some will be overwritten by the circles)
    pub fn draw_border(&self, pixels: Pixels, Color(color): Color) {
        for y in 0 .. config::BORDER_THICKNESS {
            for x in 0..self.display_width {
                unsafe { (*(*pixels)[y])[x] = color; }
            }
        }

        for y in self.display_height - config::BORDER_THICKNESS .. self.display_height {
            for x in 0..self.display_width {
                unsafe { (*(*pixels)[y])[x] = color; }
            }
        }

        for x in 0 .. config::BORDER_THICKNESS {
            for y in 0..self.display_height {
                unsafe { (*(*pixels)[y])[x] = color; }
            }
        }

        for x in self.display_width - config::BORDER_THICKNESS .. self.display_width {
            for y in 0..self.display_height {
                unsafe { (*(*pixels)[y])[x] = color; }
            }
        }
    }

    /// This draws the outside of a circle bounded in a square; the part of the square not in the circle. On the boundary, it draws a border
    /// It does this four times, for each corner of a rectangle
    pub fn draw_bordered_circles(&self, pixels: Pixels, rect: Rectangle, radius: usize, thickness: usize, Color(border_color): Color, Color(outside_color): Color) {
        let square_radius: usize = square(radius);
        let square_outer_radius: usize = square(radius + thickness);
        
        for y in rect.top_left.1 .. rect.top_left.1 + radius {
            for x in rect.top_left.0 .. rect.top_left.0 + radius {
                let square_dist = square_distance(x, y, rect.top_left.0 + radius - 1, rect.top_left.1 + radius - 1);
                if square_dist < square_radius {
                    continue
                } else if square_dist < square_outer_radius {
                    unsafe { (*(*pixels)[y])[x] = border_color; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color; }
                }
            }
        }

        for y in rect.top_left.1 .. rect.top_left.1 + radius {
            for x in rect.bottom_right.0 - radius .. rect.bottom_right.0 {
                let square_dist = square_distance(x, y, rect.bottom_right.0 - radius, rect.top_left.1 + radius - 1);
                if square_dist < square_radius {
                    continue
                } else if square_dist < square_outer_radius {
                    unsafe { (*(*pixels)[y])[x] = border_color; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color; }
                }
            }
        }

        for y in rect.bottom_right.1 - radius .. rect.bottom_right.1 {
            for x in rect.top_left.0 .. rect.top_left.0 + radius {
                let square_dist = square_distance(x, y, rect.top_left.0 + radius - 1, rect.bottom_right.1 - radius);
                if square_dist < square_radius {
                    continue
                } else if square_dist < square_outer_radius {
                    unsafe { (*(*pixels)[y])[x] = border_color; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color; }
                }
            }
        }

        for y in rect.bottom_right.1 - radius .. rect.bottom_right.1 {
            for x in rect.bottom_right.0 - radius .. rect.bottom_right.0 {
                let square_dist = square_distance(x, y, rect.bottom_right.0 - radius, rect.bottom_right.1 - radius);
                if square_dist < square_radius {
                    continue
                } else if square_dist < square_outer_radius {
                    unsafe { (*(*pixels)[y])[x] = border_color; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color; }
                }
            }
        }
    }

    /// This draws a workspace bubble
    pub fn draw_bubble(&self, pixels: Pixels, rect: Rectangle, radius: usize, inside_color: Color, outside_color: Color) {
        // Draw the inside rect
        self.draw_rect(pixels, rect, inside_color);
        // Draw the border circles
        self.draw_bordered_circles(pixels, rect, radius, 0, inside_color, outside_color);
    }

    /// This draws the workspace bubbles to the display
    pub fn draw_workspaces(&self, pixels: Pixels, workspaces: &[WorkspaceState]) {
        // Voodoo magic aligning bullshit
        let y_coord: f32 = 3.0 * self.display_height as f32 / 4.0 - config::WORKSPACE_BUBBLE_HEIGHT as f32 / 2.0;

        for i in 0..config::DISPLAYED_WORKSPACES {
            let x_coord: f32 = self.display_width as f32 / 2.0 + (i as f32 - config::DISPLAYED_WORKSPACES as f32 / 2.0) * (config::WORKSPACE_BUBBLE_WIDTH + config::WORKSPACE_BUBBLE_PADDING) as f32;
            let color = match workspaces[i] {
                WorkspaceState::Active => config::BLUE,
                WorkspaceState::InactiveWithWindows => config::BACKGROUND_BLUE,
                WorkspaceState::InactiveEmpty => config::BACKGROUND2,
            };
            let rect = Rectangle {
                top_left: (x_coord as usize, y_coord as usize),
                bottom_right: (x_coord as usize + config::WORKSPACE_BUBBLE_WIDTH, y_coord as usize + config::WORKSPACE_BUBBLE_HEIGHT),
            };
            self.draw_bubble(pixels, rect, config::WORKSPACE_BUBBLE_RADIUS, color, config::BACKGROUND0);
        }
    }

    /// This draws all of the information to the display, including the current workspace, battery percentage, time, and volume
    pub fn draw_display(&self, pixels: Pixels) {
        let display = Rectangle {
            top_left: (0, 0),
            bottom_right: (self.display_width, self.display_height),
        };

        // Fill the display
        self.draw_rect(pixels, display, config::BACKGROUND0);

        // If BORDER_THICKNESS is too large, the function won't work as intended
        if config::BORDER_THICKNESS < self.display_width && config::BORDER_THICKNESS < self.display_height {
            self.draw_border(pixels, config::BACKGROUND0);
        }

        // If BORDER_RADIUS or BORDER_THICKNESS is too large, the circle drawing function won't work as intended, so we have to check that the circles won't overlap
        if config::BORDER_RADIUS + config::BORDER_THICKNESS < self.display_width / 2 && config::BORDER_RADIUS + config::BORDER_THICKNESS < self.display_height / 2 {
            // Draw circles for the edges of the rectangle
            self.draw_bordered_circles(pixels, display, config::BORDER_RADIUS, config::BORDER_THICKNESS, config::BACKGROUND1, config::TRANSPARENT);
        }

        // The bounds check for this was annoying enough that I decided not to write it
        self.draw_workspaces(pixels, &self.workspaces);

        self.draw_text(pixels, (20, 14), &self.time.0, self.time.1, config::BACKGROUND0);
        self.draw_text(pixels, (130, 14), &self.power.0, self.power.1, config::BACKGROUND0);
        self.draw_text(pixels, (200, 14), &self.volume.0, self.volume.1, config::BACKGROUND0);
        //self.draw_text(pixels, (20, 14), "MaPPdD!", config::RED, config::BACKGROUND0);
    }
}
