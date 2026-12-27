use crate::config;
use crate::misc_types::*;
use std::time::Duration;

#[derive(Clone, Hash, PartialEq, Eq, Debug, Default)]
pub struct State {
    pub display_width: usize,
    pub display_height: usize,
    pub dt: Duration,
    pub workspaces: Vec<WorkspaceState>,
    pub shown: bool,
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
    pub fn draw_bordered_circle(&self, pixels: Pixels, rect: Rectangle, radius: usize, thickness: usize, Color(border_color): Color, Color(outside_color): Color) {
        for y in rect.top_left.1 .. rect.top_left.1 + radius {
            for x in rect.top_left.0 .. rect.top_left.0 + radius {
                let square_dist = square_distance(x, y, rect.top_left.0 + radius - 1, rect.top_left.1 + radius - 1);
                if square_dist < square(radius) {
                    continue
                } else if square_dist < square(radius + thickness) {
                    unsafe { (*(*pixels)[y])[x] = border_color; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color; }
                }
            }
        }

        for y in rect.top_left.1 .. rect.top_left.1 + radius {
            for x in rect.bottom_right.0 - radius .. rect.bottom_right.0 {
                let square_dist = square_distance(x, y, rect.bottom_right.0 - radius, rect.top_left.1 + radius - 1);
                if square_dist < square(radius) {
                    continue
                } else if square_dist < square(radius + thickness) {
                    unsafe { (*(*pixels)[y])[x] = border_color; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color; }
                }
            }
        }

        for y in rect.bottom_right.1 - radius .. rect.bottom_right.1 {
            for x in rect.top_left.0 .. rect.top_left.0 + radius {
                let square_dist = square_distance(x, y, rect.top_left.0 + radius - 1, rect.bottom_right.1 - radius);
                if square_dist < square(radius) {
                    continue
                } else if square_dist < square(radius + thickness) {
                    unsafe { (*(*pixels)[y])[x] = border_color; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color; }
                }
            }
        }

        for y in rect.bottom_right.1 - radius .. rect.bottom_right.1 {
            for x in rect.bottom_right.0 - radius .. rect.bottom_right.0 {
                let square_dist = square_distance(x, y, rect.bottom_right.0 - radius, rect.bottom_right.1 - radius);
                if square_dist < square(radius) {
                    continue
                } else if square_dist < square(radius + thickness) {
                    unsafe { (*(*pixels)[y])[x] = border_color; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color; }
                }
            }
        }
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
            self.draw_rect(pixels, rect, color);
            self.draw_bordered_circle(pixels, rect, config::WORKSPACE_BUBBLE_RADIUS, 0, config::BACKGROUND0, config::BACKGROUND0);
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
            self.draw_border(pixels, config::BACKGROUND1);
        }

        // If BORDER_RADIUS or BORDER_THICKNESS is too large, the circle drawing function won't work as intended, so we have to check that the circles won't overlap
        if config::BORDER_RADIUS + config::BORDER_THICKNESS < self.display_width / 2 && config::BORDER_RADIUS + config::BORDER_THICKNESS < self.display_height / 2 {
            // Draw circles for the edges of the rectangle
            self.draw_bordered_circle(pixels, display, config::BORDER_RADIUS, config::BORDER_THICKNESS, config::BACKGROUND1, config::TRANSPARENT);
        }

        // The bounds check for this was annoying enough that I decided not to write it
        self.draw_workspaces(pixels, &self.workspaces);
    }
}
