use crate::config;
use crate::misc_types::*;
use std::time::Duration;
use fontdue::{Font, FontSettings};

#[derive(Clone, Debug, Hash)]
pub struct FontData(Font);

impl Default for FontData {
    fn default() -> Self {
        let settings = FontSettings::default();
        let font = Font::from_bytes(config::FONT, settings).expect("Font should be correct");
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
    // Storing the string, color, and text width instead of the actual value for efficiency
    pub power: (String, Color, usize),
    pub time: (String, Color, usize),
    pub volume: (String, Color, usize),
    // This is for if the display is resized (time, power, volume)
    pub new_widths: Option<(usize, usize, usize)>,
}

const fn square(x: usize) -> usize {
    x * x
}

const fn square_distance(x1: usize, y1: usize, x2: usize, y2: usize) -> usize {
    square((x2 as isize - x1 as isize).abs() as usize) + square((y2 as isize - y1 as isize).abs() as usize)
}

impl State {
    /// Initializes a new state as shown, with the stats initialized correctly
    pub fn new() -> Self {
        use crate::stats::{get_workspaces, get_time, get_power, get_volume};
        use crate::config::{format_time, format_power, format_volume, color_time, color_power, color_volume};

        let mut state = Self::default();

        // Start the display as shown, instead of being hidden by default
        state.shown = true;

        state.workspaces = match get_workspaces() {
            Ok(workspaces) => workspaces,
            Err(err) => {
                eprintln!("ERROR GETTING WORKSPACES (initializing): {}", err);
                let mut workspaces = Vec::new();
                workspaces.resize_with(config::NUM_WORKSPACES, || WorkspaceState::Empty);
                workspaces
            }
        };

        let time = match get_time() {
            Ok(t) => t,
            Err(err) => {
                eprintln!("ERROR GETTING TIME (initializing): {}", err);
                (0, 0)
            }
        };
        let formatted_time = format_time(time);
        let time_width = state.get_text_width(&formatted_time);
        state.time = (formatted_time, color_time(time), time_width);

        let power = match get_power() {
            Ok(pow) => pow,
            Err(err) => {
                eprintln!("ERROR GETTING POWER (initializing): {}", err);
                (0, false)
            },
        };
        let formatted_power = format_power(power);
        let power_width = state.get_text_width(&formatted_power);
        state.power = (formatted_power, color_power(power), power_width);

        let volume = match get_volume() {
            Ok(vol) => vol,
            Err(err) => {
                eprintln!("ERROR GETTING VOLUME (initializing): {}", err);
                (0, false)
            }
        };
        let formatted_volume = format_volume(volume);
        let volume_width = state.get_text_width(&formatted_volume);
        state.volume = (formatted_volume, color_volume(volume), volume_width);

        state
    }

    /// Gets the width that a string of text would be displayed as in pixels
    pub fn get_text_width(&self, text: &str) -> usize {
        let font = &self.font_data.0;

        let mut current_x: usize = 0;
        for ch in text.chars() {
            let (metrics, _) = font.rasterize_subpixel(ch, config::FONT_SIZE as f32);

            current_x += metrics.width + config::LETTER_SPACING;

            if ch == ' ' {
                current_x += config::SPACE_WIDTH;
            }
        }

        current_x.checked_sub(config::LETTER_SPACING).unwrap_or(0)
    }

    /// Draws text to the screen and returns its width
    pub fn draw_text(&self, pixels: Pixels, (x_coord, y_coord): (usize, usize), text: &str, text_color: Color, background_color: Color) -> usize {
        let font = &self.font_data.0;

        let mut current_x = x_coord;
        for ch in text.chars() {
            let (metrics, bitmap) = font.rasterize_subpixel(ch, config::FONT_SIZE as f32);

            for i in 0 .. bitmap.len() / 3 {
                let x = i % metrics.width;
                let y = i / metrics.width;

                let red_overlap   : f32 = bitmap[i * 3 + 0] as f32 / 255.0;
                let green_overlap : f32 = bitmap[i * 3 + 1] as f32 / 255.0;
                let blue_overlap  : f32 = bitmap[i * 3 + 2] as f32 / 255.0;

                let Color(color) = Color::lerp_components(background_color, text_color, (red_overlap, green_overlap, blue_overlap, 0.5));

                let pixel_x = current_x + x;
                // This is some sorcery right here
                let pixel_y = (y_coord + y) as i32 - metrics.ymin + config::FONT_SIZE as i32 - metrics.height as i32;

                if (pixel_x as usize) < self.display_width && (pixel_y as usize) < self.display_height {
                    unsafe {
                        (*(*pixels)[pixel_y as usize])[pixel_x as usize] = color;
                    }
                }
            }

            current_x += metrics.width + config::LETTER_SPACING;

            if ch == ' ' {
                current_x += config::SPACE_WIDTH;
            }
        }

        (current_x - x_coord).checked_sub(config::LETTER_SPACING).unwrap_or(0)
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
    pub fn draw_border(&self, pixels: Pixels, thickness: usize, Color(color): Color) {
        // If thickness is too large, the function won't work as intended
        if !(thickness < self.display_width / 2 && thickness < self.display_height / 2) {
            return;
        }

        for y in 0 .. thickness {
            for x in 0 .. self.display_width {
                unsafe { (*(*pixels)[y])[x] = color; }
            }
        }

        for y in self.display_height - thickness .. self.display_height {
            for x in 0 .. self.display_width {
                unsafe { (*(*pixels)[y])[x] = color; }
            }
        }

        for x in 0 .. thickness {
            for y in 0 .. self.display_height {
                unsafe { (*(*pixels)[y])[x] = color; }
            }
        }

        for x in self.display_width - thickness .. self.display_width {
            for y in 0 .. self.display_height {
                unsafe { (*(*pixels)[y])[x] = color; }
            }
        }
    }

    /// This draws the outside of a circle bounded in a square; the part of the square not in the circle. On the boundary, it draws a border
    /// It does this four times, for each corner of a rectangle
    pub fn draw_bordered_circles(&self, pixels: Pixels, rect: Rectangle, radius: usize, thickness: usize, Color(border_color): Color, Color(outside_color): Color) {
        let outer_radius = radius + thickness;

        // If radius or thickness is too large, the function won't work as intended, so we have to check that the circles won't overlap
        if !(outer_radius < self.display_width / 2 && outer_radius < self.display_height / 2) {
            return;
        }

        let square_radius: usize = square(radius);
        let square_outer_radius: usize = square(outer_radius);
        
        for y in rect.top_left.1 .. rect.top_left.1 + outer_radius {
            for x in rect.top_left.0 .. rect.top_left.0 + outer_radius {
                let square_dist = square_distance(x, y, rect.top_left.0 + outer_radius - 1, rect.top_left.1 + outer_radius - 1);
                if square_dist < square_radius {
                    continue
                } else if square_dist < square_outer_radius {
                    unsafe { (*(*pixels)[y])[x] = border_color; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color; }
                }
            }
        }

        for y in rect.top_left.1 .. rect.top_left.1 + outer_radius {
            for x in rect.bottom_right.0 - outer_radius .. rect.bottom_right.0 {
                let square_dist = square_distance(x, y, rect.bottom_right.0 - outer_radius, rect.top_left.1 + outer_radius - 1);
                if square_dist < square_radius {
                    continue
                } else if square_dist < square_outer_radius {
                    unsafe { (*(*pixels)[y])[x] = border_color; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color; }
                }
            }
        }

        for y in rect.bottom_right.1 - outer_radius .. rect.bottom_right.1 {
            for x in rect.top_left.0 .. rect.top_left.0 + outer_radius {
                let square_dist = square_distance(x, y, rect.top_left.0 + outer_radius - 1, rect.bottom_right.1 - outer_radius);
                if square_dist < square_radius {
                    continue
                } else if square_dist < square_outer_radius {
                    unsafe { (*(*pixels)[y])[x] = border_color; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color; }
                }
            }
        }

        for y in rect.bottom_right.1 - outer_radius .. rect.bottom_right.1 {
            for x in rect.bottom_right.0 - outer_radius .. rect.bottom_right.0 {
                let square_dist = square_distance(x, y, rect.bottom_right.0 - outer_radius, rect.bottom_right.1 - outer_radius);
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

    /// This draws the outside of a circle bounded in a square; the part of the square not in the circle. On the boundary, it draws a border
    /// It does this four times, for each corner of a rectangle
    /// TODO make the borders look nicer please, probably with subpixel coloring
    pub fn draw_bubble_circles(&self, pixels: Pixels, rect: Rectangle, radius: usize, thickness: usize, inside_color: Color, outside_color: Color) {
        let outer_radius = radius + thickness;

        // If radius or thickness is too large, the function won't work as intended, so we have to check that the circles won't overlap
        if !(outer_radius < self.display_width / 2 && outer_radius < self.display_height / 2) {
            return;
        }

        let square_radius: usize = square(radius);
        let square_outer_radius: usize = square(outer_radius);
        
        for y in rect.top_left.1 .. rect.top_left.1 + outer_radius {
            for x in rect.top_left.0 .. rect.top_left.0 + outer_radius {
                let square_dist = square_distance(x, y, rect.top_left.0 + outer_radius - 1, rect.top_left.1 + outer_radius - 1);
                if square_dist < square_radius {
                    continue
                } else if square_dist < square_outer_radius {
                    unsafe { (*(*pixels)[y])[x] = inside_color.0; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color.0; }
                }
            }
        }

        for y in rect.top_left.1 .. rect.top_left.1 + outer_radius {
            for x in rect.bottom_right.0 - outer_radius .. rect.bottom_right.0 {
                let square_dist = square_distance(x, y, rect.bottom_right.0 - outer_radius, rect.top_left.1 + outer_radius - 1);
                if square_dist < square_radius {
                    continue
                } else if square_dist < square_outer_radius {
                    unsafe { (*(*pixels)[y])[x] = inside_color.0; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color.0; }
                }
            }
        }

        for y in rect.bottom_right.1 - outer_radius .. rect.bottom_right.1 {
            for x in rect.top_left.0 .. rect.top_left.0 + outer_radius {
                let square_dist = square_distance(x, y, rect.top_left.0 + outer_radius - 1, rect.bottom_right.1 - outer_radius);
                if square_dist < square_radius {
                    continue
                } else if square_dist < square_outer_radius {
                    unsafe { (*(*pixels)[y])[x] = inside_color.0; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color.0; }
                }
            }
        }

        for y in rect.bottom_right.1 - outer_radius .. rect.bottom_right.1 {
            for x in rect.bottom_right.0 - outer_radius .. rect.bottom_right.0 {
                let square_dist = square_distance(x, y, rect.bottom_right.0 - outer_radius, rect.bottom_right.1 - outer_radius);
                if square_dist < square_radius {
                    continue
                } else if square_dist < square_outer_radius {
                    unsafe { (*(*pixels)[y])[x] = inside_color.0; }
                } else {
                    unsafe { (*(*pixels)[y])[x] = outside_color.0; }
                }
            }
        }
    }

    /// This draws a workspace bubble
    pub fn draw_bubble(&self, pixels: Pixels, rect: Rectangle, radius: usize, inside_color: Color, outside_color: Color) {
        // Draw the inside rect
        self.draw_rect(pixels, rect, inside_color);
        // Draw the border circles
        self.draw_bubble_circles(pixels, rect, radius, 0, inside_color, outside_color);
    }

    /// This draws the stats like the time, power, and volume (probably in that order)
    /// Outputs widths of each of the stats (time, power, volume)
    pub fn draw_stats(&self, pixels: Pixels) -> (usize, usize, usize) {
        let y_coord: usize = config::PADDING.top;

        let time_x_relative = 0;
        let power_x_relative = time_x_relative + self.time.2 + config::TEXT_PADDING;
        let volume_x_relative = power_x_relative + self.power.2 + config::TEXT_PADDING;

        // Logic to make sure that the stats text is centered even if the workspaces take up more space
        let width = volume_x_relative + self.volume.2 - time_x_relative;
        let width_difference = self.display_width - config::PADDING.left - config::PADDING.right - width;
        let offset = config::PADDING.left + width_difference / 2;

        let time_x_coord = offset + time_x_relative;
        let power_x_coord = offset + power_x_relative;
        let volume_x_coord = offset + volume_x_relative;

        let time_width = self.draw_text(pixels, (time_x_coord, y_coord), &self.time.0, self.time.1, config::BACKGROUND_COLOR);
        let power_width = self.draw_text(pixels, (power_x_coord, y_coord), &self.power.0, self.power.1, config::BACKGROUND_COLOR);
        let volume_width = self.draw_text(pixels, (volume_x_coord, y_coord), &self.volume.0, self.volume.1, config::BACKGROUND_COLOR);

        (time_width, power_width, volume_width)
    }

    /// This draws the workspace bubbles to the display
    pub fn draw_workspaces(&self, pixels: Pixels, workspaces: &[WorkspaceState]) {
        let y_coord: usize = config::PADDING.top + config::FONT_SIZE as usize + config::ROW_PADDING;

        for i in 0..config::NUM_WORKSPACES {
            let x_coord: f32 = self.display_width as f32 / 2.0 + (i as f32 - config::NUM_WORKSPACES as f32 / 2.0) * (config::WORKSPACE_BUBBLE_WIDTH + config::WORKSPACE_BUBBLE_PADDING) as f32;
            let color = match workspaces[i] {
                WorkspaceState::Active => config::WORKSPACE_ACTIVE_COLOR,
                WorkspaceState::Inactive => config::WORKSPACE_INACTIVE_COLOR,
                WorkspaceState::Empty => config::WORKSPACE_EMPTY_COLOR,
            };
            let rect = Rectangle {
                top_left: (x_coord as usize, y_coord),
                bottom_right: (x_coord as usize + config::WORKSPACE_BUBBLE_WIDTH, y_coord + config::WORKSPACE_BUBBLE_HEIGHT),
            };
            self.draw_bubble(pixels, rect, config::WORKSPACE_BUBBLE_RADIUS, color, config::BACKGROUND_COLOR);
        }
    }

    /// This draws all of the information to the display, including the current workspace, battery percentage, time, and volume
    /// Outputs widths of each of the stats (time, power, volume)
    pub fn draw_display(&self, pixels: Pixels) -> (usize, usize, usize) {
        let display = Rectangle {
            top_left: (0, 0),
            bottom_right: (self.display_width, self.display_height),
        };

        // Fill the display
        self.draw_rect(pixels, display, config::BACKGROUND_COLOR);
        // Draw the border
        self.draw_border(pixels, config::BORDER_THICKNESS, config::BORDER_COLOR);
        // Draw circles for the edges of the rectangle
         self.draw_bordered_circles(pixels, display, config::BORDER_RADIUS, config::BORDER_THICKNESS, config::BORDER_COLOR, config::TRANSPARENT);
        // Draw the workspaces
        self.draw_workspaces(pixels, &self.workspaces);
        // Draw the stats like the time, volume, and power
        let new_widths = self.draw_stats(pixels);

        new_widths
    }

    /// Get the width that the display should be
    pub fn get_desired_width(&self) -> usize {
        let sides = config::PADDING.left + config::PADDING.right;
        let time_text = self.time.2;
        let power_text = self.power.2;
        let volume_text = self.volume.2;
        let bubbles = config::WORKSPACE_BUBBLE_WIDTH * config::NUM_WORKSPACES + config::WORKSPACE_BUBBLE_PADDING * (config::NUM_WORKSPACES.checked_sub(1).unwrap_or(0));
        let text_padding = config::TEXT_PADDING * 2;
        sides + usize::max(time_text + power_text + volume_text + text_padding, bubbles)
    }

    /// Get the height that the display should be
    pub fn get_desired_height(&self) -> usize {
        let sides = config::PADDING.top + config::PADDING.bottom;
        let text = config::FONT_SIZE as usize;
        let row_padding = config::ROW_PADDING;
        let bubbles = config::WORKSPACE_BUBBLE_HEIGHT;
        sides + text + row_padding + bubbles
    }
}
