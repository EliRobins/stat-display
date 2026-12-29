use crate::{
    client::{Color, Pixels},
    misc_types::{WorkspaceState, Rectangle},
    config,
};
use fontdue::{Font, FontSettings};

/// Wraps a `fontdue::Font` so that `Default` can be implemented with the
/// correct initial values.
#[derive(Clone, Debug, Hash)]
pub struct FontData(Font);

impl Default for FontData {
    fn default() -> Self {
        let settings = FontSettings::default();
        let font = Font::from_bytes(config::FONT, settings).expect("font should be correct");
        Self(font)
    }
}

/// Represents the state of the display.
#[derive(Clone, Debug, Hash, Default)]
pub struct State {
    pub display_width: usize,
    pub display_height: usize,
    pub shown: bool,
    pub font_data: FontData,
    pub workspaces: Vec<WorkspaceState>,
    // Stores the string, color, and text width instead of the actual value for efficiency
    pub power: (String, Color, usize),
    pub time: (String, Color, usize),
    pub volume: (String, Color, usize),
    // This is for if the display is resized, in the order (time, power, volume)
    pub new_widths: Option<(usize, usize, usize)>,
}

const fn square_distance((x1, y1): (f32, f32), (x2, y2): (f32, f32)) -> f32 {
    (x2 - x1) * (x2 - x1) + (y2 - y1) * (y2 - y1)
}

/// Samples in a grid centered at a the first point of length 1 pixel to check the
/// distance to the second point. Returns a float representing how many of the samples
/// were within the distance.
fn sample_point((x1, y1): (usize, usize), (x2, y2): (usize, usize), radius: usize, samples: usize) -> f32 {
    // Squared for efficiency with `square_distance`
    let square_radius = (radius * radius) as f32;

    // The number of sample points that were within range
    let mut num_inside: usize = 0;

    for x in 0..samples {
        for y in 0..samples {
            // We need to subtract 0.5 here so that the offsets goes from -0.5 to 0.5
            let offset_x = x as f32 / samples as f32 - 0.5;
            let offset_y = y as f32 / samples as f32 - 0.5;

            let square_dist = square_distance((x1 as f32 + offset_x, y1 as f32 + offset_y), (x2 as f32, y2 as f32));

            // If the distance is less than the radius (equivalent), then we should
            // increment `num_inside` since we've found another point within range
            if square_dist < square_radius {
                num_inside += 1;
            }
        }
    }

    // We need to divide by `samples * samples` because we're sampling inside a
    // `samples` by `samples` grid -- we need to square the side length to get the area
    num_inside as f32 / (samples * samples) as f32
}

impl State {
    /// Initializes a new state. The state has shown set to `true` by default.
    ///
    /// This function also initializes each of the states stats fields
    /// (`workspaces`, `time`, `power`, `volume`) based on their appropriate values.
    ///
    /// Upon failure, an error message is printed and a default value is chosen.
    /// # Failure Defaults
    ///
    /// * For the `workspaces` field, the default value is a `Vec<WorkspaceState>`
    ///   filled with `WorkspaceState::Empty`
    /// * For the `time` field, the default value is `(0, 0)`, which corresponds to
    ///   12:00 AM.
    /// * For the `power` field, the default value is `(0, false)`, which corresponds
    ///   to a non-charging battery at 0% charge
    /// * For the `volume` field, the default value is `(0, false)`, which corresponds
    ///   to a muted speaker at 0% volume
    pub fn new() -> Self {
        use crate::stats::{get_workspaces, get_time, get_power, get_volume};
        use crate::config::{format_time, format_power, format_volume, color_time, color_power, color_volume};

        let mut state = Self {
            // Start the display as shown, instead of being hidden by default
            shown: true,
            workspaces: match get_workspaces() {
                Ok(workspaces) => workspaces,
                Err(err) => {
                    eprintln!("ERROR GETTING WORKSPACES (initializing): {}", err);
                    let mut workspaces = Vec::new();
                    workspaces.resize_with(config::NUM_WORKSPACES, || WorkspaceState::Empty);
                    workspaces
                }
            },
            .. Self::default()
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

    /// Returns the width that a string of text would be displayed as in pixels, based on
    /// the font stored, `crate::config::FONT_SIZE`, `crate::config::LETTER_SPACING`,
    /// and `crate::config::SPACE_WIDTH`.
    /// # Arguments
    ///
    /// * `text` - The text to print.
    /// # Returns
    ///
    /// * `usize` - The width in pixels of the text.
    pub fn get_text_width(&self, text: &str) -> usize {
        let font = &self.font_data.0;

        let mut current_x: usize = 0;
        for ch in text.chars() {
            let (metrics, _) = font.rasterize(ch, config::FONT_SIZE as f32);

            current_x += metrics.width + config::LETTER_SPACING;

            // Since the space character doesn't get processed with a width, we have to add it ourselves
            if ch == ' ' {
                current_x += config::SPACE_WIDTH;
            }
        }

        // Subtract the additional `config::LETTER_SPACING` that was added on at the end
        current_x.saturating_sub(config::LETTER_SPACING)
    }

    /// Draws text to a pixel buffer in a certain color, on a certain background color.
    /// Returns the width in pixels of the text drawn.
    /// # Arguments
    ///
    /// * `pixels` - A mutable reference to the pixel buffer to draw onto.
    /// * `(x_coord, y_coord)` - The coordinates in the pixel buffer to draw the top-left
    ///   of the text at.
    /// * `text` - The text to draw.
    /// * `text_color` - The color of the text.
    /// * `background_color` - The color of the background.
    /// # Returns
    ///
    /// * `usize` - The width in pixels of the text drawn.
    fn draw_text(&self, pixels: &mut Pixels, (x_coord, y_coord): (usize, usize), text: &str, text_color: Color, background_color: Color) -> usize {
        let font = &self.font_data.0;

        let mut current_x = x_coord;
        for ch in text.chars() {
            let (metrics, bitmap) = font.rasterize(ch, config::FONT_SIZE as f32);

            for (index, value) in bitmap.into_iter().enumerate() {
                let x = index % metrics.width;
                let y = index / metrics.width;

                // Interpolate the color based on the value of the pixel
                let t: f32 = value as f32 / 255.0;
                let color = Color::lerp(background_color, text_color, t);

                let pixel_x = current_x + x;
                // Align the pixel's height correctly based on the metrics
                let pixel_y = (y_coord + y) as i32 - metrics.ymin + config::FONT_SIZE as i32 - metrics.height as i32;

                if pixel_x < self.display_width && (pixel_y as usize) < self.display_height {
                    pixels.set(pixel_x, pixel_y as usize, color);
                }
            }

            current_x += metrics.width + config::LETTER_SPACING;

            // Since the space character doesn't get processed with a width, we have to add it ourselves
            if ch == ' ' {
                current_x += config::SPACE_WIDTH;
            }
        }

        // Offset the `current_x` value by the starting `x_coord`, then subtract the
        // additional `config::LETTER_SPACING` that was added on at the end
        (current_x - x_coord).saturating_sub(config::LETTER_SPACING)
    }

    /// Draws a rectangle to a pixel buffer in a certain color.
    /// # Arguments
    ///
    /// * `pixels` - A mutable reference to the pixel buffer to draw the rectangle onto.
    /// * `rect` - A reference to the rectangle to draw onto the pixel buffer.
    /// * `color` - The color to draw the rectangle in.
    pub fn draw_rect(&self, pixels: &mut Pixels, rect: &Rectangle, color: Color) {
        for y in rect.top_left.1..rect.bottom_right.1 {
            for x in rect.top_left.0..rect.bottom_right.0 {
                pixels.set(x, y, color);
            }
        }
    }

    /// Draws a rectangular border to a pixel buffer in a certain color. The border
    /// goes around the entire boundary of the pixel buffer.
    /// # Arguments
    ///
    /// * `pixels` - A mutable reference to the pixel buffer to draw the border onto.
    /// * `thickness` - The thickness of the border in pixels.
    /// * `color` - The color to draw to border in.
    fn draw_border(&self, pixels: &mut Pixels, thickness: usize, color: Color) {
        // Ensure that the thickness is not too large
        if !(thickness < self.display_width / 2 && thickness < self.display_height / 2) {
            return;
        }

        for y in 0 .. thickness {
            for x in 0 .. self.display_width {
                pixels.set(x, y, color);
            }
        }

        for y in self.display_height - thickness .. self.display_height {
            for x in 0 .. self.display_width {
                pixels.set(x, y, color);
            }
        }

        for x in 0 .. thickness {
            for y in 0 .. self.display_height {
                pixels.set(x, y, color);
            }
        }

        for x in self.display_width - thickness .. self.display_width {
            for y in 0 .. self.display_height {
                pixels.set(x, y, color);
            }
        }
    }

    /// Rounds each of the corners of a rectangle in a pixel buffer.
    /// # Arguments
    ///
    /// * `pixels` - A mutable reference to the pixel buffer to draw the rectangle rounding onto.
    /// * `rect` - A reference to the rectangle to round the corners of.
    /// * `radius` - The radius for the rounding circle at each of the corners.
    /// * `thickness` - The thickness of the border on the corner rounding.
    /// * `inside_color` - The color of the interior of the rectangle being rounded.
    /// * `border_color` - The color of the border of the rectangle being rounded.
    /// * `outside_color` - The color of the exterior of the rectangle being rounded.
    fn draw_corner_rounding(&self, pixels: &mut Pixels, rect: &Rectangle, radius: usize, thickness: usize, (inside_color, border_color, outside_color): (Color, Color, Color)) {
        let outer_radius = radius + thickness;

        // If radius or thickness is too large, the function won't work as intended, so we have to check that the circles won't overlap
        if !(outer_radius < self.display_width / 2 && outer_radius < self.display_height / 2) {
            return;
        }

        for y in rect.top_left.1 .. rect.top_left.1 + outer_radius {
            for x in rect.top_left.0 .. rect.top_left.0 + outer_radius {
                let t_inner = sample_point((x, y), (rect.top_left.0 + outer_radius.saturating_sub(1), rect.top_left.1 + outer_radius.saturating_sub(1)), radius, config::ANTIALIASING_SAMPLES);
                let t_outer = sample_point((x, y), (rect.top_left.0 + outer_radius.saturating_sub(1), rect.top_left.1 + outer_radius.saturating_sub(1)), outer_radius, config::ANTIALIASING_SAMPLES);
                if t_inner == 1.0 && t_outer == 1.0 {
                    continue;
                } else if 0.0 < t_inner && t_inner < 1.0 {
                    let color = Color::lerp(border_color, inside_color, t_inner);
                    pixels.set(x, y, color);
                } else {
                    let color = Color::lerp(outside_color, border_color, t_outer);
                    pixels.set(x, y, color);
                }
            }
        }

        for y in rect.top_left.1 .. rect.top_left.1 + outer_radius {
            for x in rect.bottom_right.0 - outer_radius .. rect.bottom_right.0 {
                let t_inner = sample_point((x, y), (rect.bottom_right.0.saturating_sub(outer_radius), rect.top_left.1 + outer_radius.saturating_sub(1)), radius, config::ANTIALIASING_SAMPLES);
                let t_outer = sample_point((x, y), (rect.bottom_right.0.saturating_sub(outer_radius), rect.top_left.1 + outer_radius.saturating_sub(1)), outer_radius, config::ANTIALIASING_SAMPLES);
                if t_inner == 1.0 && t_outer == 1.0 {
                    continue;
                } else if 0.0 < t_inner && t_inner < 1.0 {
                    let color = Color::lerp(border_color, inside_color, t_inner);
                    pixels.set(x, y, color);
                } else {
                    let color = Color::lerp(outside_color, border_color, t_outer);
                    pixels.set(x, y, color);
                }
            }
        }

        for y in rect.bottom_right.1 - outer_radius .. rect.bottom_right.1 {
            for x in rect.top_left.0 .. rect.top_left.0 + outer_radius {
                let t_inner = sample_point((x, y), (rect.top_left.0 + outer_radius.saturating_sub(1), rect.bottom_right.1.saturating_sub(outer_radius)), radius, config::ANTIALIASING_SAMPLES);
                let t_outer = sample_point((x, y), (rect.top_left.0 + outer_radius.saturating_sub(1), rect.bottom_right.1.saturating_sub(outer_radius)), outer_radius, config::ANTIALIASING_SAMPLES);
                if t_inner == 1.0 && t_outer == 1.0 {
                    continue;
                } else if 0.0 < t_inner && t_inner < 1.0 {
                    let color = Color::lerp(border_color, inside_color, t_inner);
                    pixels.set(x, y, color);
                } else {
                    let color = Color::lerp(outside_color, border_color, t_outer);
                    pixels.set(x, y, color);
                }
            }
        }

        for y in rect.bottom_right.1 - outer_radius .. rect.bottom_right.1 {
            for x in rect.bottom_right.0 - outer_radius .. rect.bottom_right.0 {
                let t_inner = sample_point((x, y), (rect.bottom_right.0.saturating_sub(outer_radius), rect.bottom_right.1.saturating_sub(outer_radius)), radius, config::ANTIALIASING_SAMPLES);
                let t_outer = sample_point((x, y), (rect.bottom_right.0.saturating_sub(outer_radius), rect.bottom_right.1.saturating_sub(outer_radius)), outer_radius, config::ANTIALIASING_SAMPLES);
                if t_inner == 1.0 && t_outer == 1.0 {
                    continue;
                } else if 0.0 < t_inner && t_inner < 1.0 {
                    let color = Color::lerp(border_color, inside_color, t_inner);
                    pixels.set(x, y, color);
                } else {
                    let color = Color::lerp(outside_color, border_color, t_outer);
                    pixels.set(x, y, color);
                }
            }
        }
    }

    /// Rounds each of the corners of a bubble in a pixel buffer.
    /// # Arguments
    ///
    /// * `pixels` - A mutable reference to the pixel buffer to draw the bubble rounding onto.
    /// * `rect` - A reference to the bubble rectangle to round the corners of.
    /// * `radius` - The radius for the rounding circle at each of the corners.
    /// * `inside_color` - The color of the interior of the bubble being rounded.
    /// * `outside_color` - The color of the exterior of the bubble being rounded.
    fn draw_bubble_rounding(&self, pixels: &mut Pixels, rect: &Rectangle, radius: usize, inside_color: Color, outside_color: Color) {
        // If radius or thickness is too large, the function won't work as intended, so we have to check that the circles won't overlap
        if !(radius < self.display_width / 2 && radius < self.display_height / 2) {
            return;
        }
        
        for y in rect.top_left.1 .. rect.top_left.1 + radius {
            for x in rect.top_left.0 .. rect.top_left.0 + radius {
                let t = sample_point((x, y), (rect.top_left.0 + radius.saturating_sub(1), rect.top_left.1 + radius.saturating_sub(1)), radius, config::ANTIALIASING_SAMPLES);
                let color = Color::lerp(outside_color, inside_color, t);
                pixels.set(x, y, color);
            }
        }

        for y in rect.top_left.1 .. rect.top_left.1 + radius {
            for x in rect.bottom_right.0 - radius .. rect.bottom_right.0 {
                let t = sample_point((x, y), (rect.bottom_right.0.saturating_sub(radius), rect.top_left.1 + radius.saturating_sub(1)), radius, config::ANTIALIASING_SAMPLES);
                let color = Color::lerp(outside_color, inside_color, t);
                pixels.set(x, y, color);
            }
        }

        for y in rect.bottom_right.1 - radius .. rect.bottom_right.1 {
            for x in rect.top_left.0 .. rect.top_left.0 + radius {
                let t = sample_point((x, y), (rect.top_left.0 + radius.saturating_sub(1), rect.bottom_right.1.saturating_sub(radius)), radius, config::ANTIALIASING_SAMPLES);
                let color = Color::lerp(outside_color, inside_color, t);
                pixels.set(x, y, color);
            }
        }

        for y in rect.bottom_right.1 - radius .. rect.bottom_right.1 {
            for x in rect.bottom_right.0 - radius .. rect.bottom_right.0 {
                let t = sample_point((x, y), (rect.bottom_right.0.saturating_sub(radius), rect.bottom_right.1.saturating_sub(radius)), radius, config::ANTIALIASING_SAMPLES);
                let color = Color::lerp(outside_color, inside_color, t);
                pixels.set(x, y, color);
            }
        }
    }

    /// Draws an individual bubble with rounding to a pixel buffer.
    /// # Arguments
    ///
    /// * `pixels` - A mutable reference to the pixel buffer to draw the bubble onto.
    /// * `rect` - A reference to the bubble rectangle to round the corners of and draw.
    /// * `inside_color` - The color of the interior of the bubble.
    /// * `outside_color` - The color of the exterior of the bubble.
    fn draw_bubble(&self, pixels: &mut Pixels, rect: &Rectangle, radius: usize, (inside_color, outside_color): (Color, Color)) {
        // Draw the initial rectangle for the bubble
        self.draw_rect(pixels, rect, inside_color);
        // Round the corners of the bubble
        self.draw_bubble_rounding(pixels, rect, radius, inside_color, outside_color);
    }

    /// Draws the stat texts in the order time, power, then volume from left to right
    /// to a pixel buffer. Returns the widths in pixels of each of the stat texts.
    /// # Arguments
    ///
    /// * `pixels` - A mutable reference to the pixel buffer to draw the stat texts onto.
    /// # Returns
    ///
    /// * `(usize, usize, usize)` - The width in pixels of the time text, then the power
    ///   text, then the volume text.
    pub fn draw_stats(&self, pixels: &mut Pixels) -> (usize, usize, usize) {
        let y_coord: usize = config::SIDE_PADDING.top;

        let time_x_relative = 0;
        let power_x_relative = time_x_relative + self.time.2 + config::TEXT_PADDING;
        let volume_x_relative = power_x_relative + self.power.2 + config::TEXT_PADDING;

        // Logic to make sure that the stats text is centered even if the workspaces take up more space
        let width = (volume_x_relative + self.volume.2).saturating_sub(time_x_relative);
        let width_difference = self.display_width.saturating_sub(config::SIDE_PADDING.left).saturating_sub(config::SIDE_PADDING.right).saturating_sub(width);
        let offset = config::SIDE_PADDING.left + width_difference / 2;

        let time_x_coord = offset + time_x_relative;
        let power_x_coord = offset + power_x_relative;
        let volume_x_coord = offset + volume_x_relative;

        let time_width = self.draw_text(pixels, (time_x_coord, y_coord), &self.time.0, self.time.1, config::BACKGROUND_COLOR);
        let power_width = self.draw_text(pixels, (power_x_coord, y_coord), &self.power.0, self.power.1, config::BACKGROUND_COLOR);
        let volume_width = self.draw_text(pixels, (volume_x_coord, y_coord), &self.volume.0, self.volume.1, config::BACKGROUND_COLOR);

        (time_width, power_width, volume_width)
    }

    /// Draws the workspace bubbles to a pixel buffer.
    /// # Arguments
    ///
    /// * `pixels` - A mutable reference to the pixel buffer to draw the workspace bubbles onto.
    /// * `workspaces` - A slice of `WorkspaceStates` of length `crate::config::NUM_WORKSPACES`
    ///   representing the states of the relevant workspaces
    pub fn draw_workspace_bubbles(&self, pixels: &mut Pixels, workspaces: &[WorkspaceState]) {
        let y_coord: usize = config::SIDE_PADDING.top + config::FONT_SIZE as usize + config::ROW_PADDING;

        for (index, workspace) in workspaces.iter().enumerate() {
            let x_coord: f32 = self.display_width as f32 / 2.0 + (index as f32 - config::NUM_WORKSPACES as f32 / 2.0) * (config::WORKSPACE_BUBBLE_WIDTH + config::WORKSPACE_BUBBLE_PADDING) as f32;
            let color = match workspace {
                WorkspaceState::Active => config::WORKSPACE_ACTIVE_COLOR,
                WorkspaceState::Inactive => config::WORKSPACE_INACTIVE_COLOR,
                WorkspaceState::Empty => config::WORKSPACE_EMPTY_COLOR,
            };
            let rect = Rectangle {
                top_left: (x_coord as usize, y_coord),
                bottom_right: (x_coord as usize + config::WORKSPACE_BUBBLE_WIDTH, y_coord + config::WORKSPACE_BUBBLE_HEIGHT),
            };
            self.draw_bubble(pixels, &rect, config::WORKSPACE_BUBBLE_RADIUS, (color, config::BACKGROUND_COLOR));
        }
    }

    /// Draws the display, the border, the stat texts, and the workspace bubbles to a
    /// pixel buffer. Returns the widths in pixels of each of the stat texts.
    /// # Arguments
    ///
    /// * `pixels` - A mutable reference to the pixel buffer to draw everything onto.
    pub fn draw_display(&self, pixels: &mut Pixels) -> (usize, usize, usize) {
        let display = Rectangle {
            top_left: (0, 0),
            bottom_right: (self.display_width, self.display_height),
        };

        // Fill the display
        self.draw_rect(pixels, &display, config::BACKGROUND_COLOR);
        // Draw the initial rectangular border
        self.draw_border(pixels, config::BORDER_THICKNESS, config::BORDER_COLOR);
        // Round the corners of the border
        self.draw_corner_rounding(pixels, &display, config::BORDER_RADIUS, config::BORDER_THICKNESS, (config::BACKGROUND_COLOR, config::BORDER_COLOR, config::TRANSPARENT));
        // Draw the workspace bubbles
        self.draw_workspace_bubbles(pixels, &self.workspaces);
        // Draw the stats (time, volume, and power)
        self.draw_stats(pixels)
    }

    /// Returns the width in pixels that the display should take up based on its padding,
    /// workspace bubbles, and stat texts.
    /// # Returns
    ///
    /// * `usize` - The width in pixels that the display should take up.
    pub fn get_desired_width(&self) -> usize {
        let sides = config::SIDE_PADDING.left + config::SIDE_PADDING.right;
        let time_text = self.time.2;
        let power_text = self.power.2;
        let volume_text = self.volume.2;
        let bubbles = config::WORKSPACE_BUBBLE_WIDTH * config::NUM_WORKSPACES + config::WORKSPACE_BUBBLE_PADDING * (config::NUM_WORKSPACES.saturating_sub(1));
        let text_padding = config::TEXT_PADDING * 2;
        sides + usize::max(time_text + power_text + volume_text + text_padding, bubbles)
    }

    /// Returns the height in pixels that the display should take up based on its padding,
    /// workspace bubbles, and stat texts.
    /// # Returns
    ///
    /// * `usize` - The height in pixels that the display should take up.
    pub fn get_desired_height(&self) -> usize {
        let sides = config::SIDE_PADDING.top + config::SIDE_PADDING.bottom;
        let text = config::FONT_SIZE as usize;
        let row_padding = config::ROW_PADDING;
        let bubbles = config::WORKSPACE_BUBBLE_HEIGHT;
        sides + text + row_padding + bubbles
    }
}
