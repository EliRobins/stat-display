use crate::{
    state::State,
    misc_types::{Rectangle, WorkspaceState},
    config,
};
use fontdue::Font;
use wayland_client::{Pixels, Color};

/// Samples in a grid centered at a the first point of length 1 pixel to check the
/// distance to the second point. Returns a float representing how many of the samples
/// were within the distance.
/// # Arguments
///
/// * `(x1, y1)` - The point to sample around.
/// * `(x2, y2)` - The point to sample the distance to.
/// * `radius` - The distance to check against.
/// * `sample_size` - The side length of the grid of sample points.
///
/// # Returns
///
/// * `f32` - The fraction of points around `(x1, y1)` that were within `radius` of
///   `(x2, y2)`. This value should alway be between 0.0 and 1.0.
fn sample_point((x1, y1): (usize, usize), (x2, y2): (usize, usize), radius: usize, sample_size: usize) -> f32 {
    const fn square_distance((x1, y1): (f32, f32), (x2, y2): (f32, f32)) -> f32 {
        (x2 - x1) * (x2 - x1) + (y2 - y1) * (y2 - y1)
    }

    // Squared for efficiency with `square_distance`
    let square_radius = (radius * radius) as f32;

    // The number of sample points that were within range
    let mut num_inside: usize = 0;

    for x in 0..sample_size {
        for y in 0..sample_size {
            // We need to subtract 0.5 here so that the offsets goes from -0.5 to 0.5
            let offset_x = x as f32 / sample_size as f32 - 0.5;
            let offset_y = y as f32 / sample_size as f32 - 0.5;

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
    num_inside as f32 / (sample_size * sample_size) as f32
}


/// Returns the width that a string of text would be displayed as in pixels, based on
/// the font stored, `crate::config::FONT_SIZE`, `crate::config::LETTER_SPACING`,
/// and `crate::config::SPACE_WIDTH`.
/// # Arguments
///
/// * `font` - The font to rasterize the characters width.
/// * `text` - The text to print.
/// # Returns
///
/// * `usize` - The width in pixels of the text.
pub fn text_width(font: &Font, text: &str) -> usize {
    use config::font;

    let mut current_x: usize = 0;
    for ch in text.chars() {
        let (metrics, _) = font.rasterize(ch, font::FONT_SIZE as f32);

        current_x += metrics.width + font::LETTER_SPACING;

        // Since the space character doesn't get processed with a width, we have to add it ourselves
        if ch == ' ' {
            current_x += font::SPACE_WIDTH;
        }
    }

    // Subtract the additional `config::LETTER_SPACING` that was added on at the end
    current_x.saturating_sub(font::LETTER_SPACING)
}

/// Draws text to a pixel buffer in a certain color, on a certain background color.
/// Returns the width in pixels of the text drawn.
/// # Arguments
///
/// * `font` - The font to rasterize the characters width.
/// * `pixels` - A mutable reference to the pixel buffer to draw onto.
/// * `(x_coord, y_coord)` - The coordinates in the pixel buffer to draw the top-left
///   of the text at.
/// * `text` - The text to draw.
/// * `text_color` - The color of the text.
/// * `background_color` - The color of the background.
/// # Returns
///
/// * `usize` - The width in pixels of the text drawn.
fn draw_text(font: &Font, pixels: &mut Pixels, (x_coord, y_coord): (usize, usize), text: &str, text_color: Color, background_color: Color) -> usize {
    use config::font;

    let mut current_x = x_coord;
    for ch in text.chars() {
        let (metrics, bitmap) = font.rasterize(ch, font::FONT_SIZE as f32);

        for (index, value) in bitmap.into_iter().enumerate() {
            let x = index % metrics.width;
            let y = index / metrics.width;

            // Interpolate the color based on the value of the pixel
            let t: f32 = f32::from(value) / 255.0;
            let color = Color::lerp(background_color, text_color, t);

            let pixel_x = current_x + x;
            // Align the pixel's height correctly based on the metrics
            let pixel_y = (y_coord + y) as i32 - metrics.ymin + font::FONT_SIZE as i32 - metrics.height as i32;

            pixels.set(pixel_x, pixel_y as usize, color);
        }

        current_x += metrics.width + font::LETTER_SPACING;

        // Since the space character doesn't get processed with a width, we have to add it ourselves
        if ch == ' ' {
            current_x += font::SPACE_WIDTH;
        }
    }

    // Offset the `current_x` value by the starting `x_coord`, then subtract the
    // additional `config::LETTER_SPACING` that was added on at the end
    (current_x - x_coord).saturating_sub(font::LETTER_SPACING)
}

/// Draws a rectangle to a pixel buffer in a certain color.
/// # Arguments
///
/// * `pixels` - A mutable reference to the pixel buffer to draw the rectangle onto.
/// * `rect` - A reference to the rectangle to draw onto the pixel buffer.
/// * `color` - The color to draw the rectangle in.
pub fn draw_rect(pixels: &mut Pixels, rect: &Rectangle, color: Color) {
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
fn draw_border(pixels: &mut Pixels, thickness: usize, color: Color) {
    let (width, height) = (pixels.width(), pixels.height());

    // Ensure that the thickness is not too large
    if !(thickness < width / 2 && thickness < height / 2) {
        return;
    }

    for y in 0 .. thickness {
        for x in 0 .. width {
            pixels.set(x, y, color);
        }
    }

    for y in height - thickness .. height {
        for x in 0 .. width {
            pixels.set(x, y, color);
        }
    }

    for x in 0 .. thickness {
        for y in 0 .. height {
            pixels.set(x, y, color);
        }
    }

    for x in width - thickness .. width {
        for y in 0 .. height {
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
fn draw_border_rounding(pixels: &mut Pixels, rect: &Rectangle, radius: usize, thickness: usize, (inside_color, border_color, outside_color): (Color, Color, Color)) {
    const fn float_eq(x: f32, y: f32) -> bool {
        (x - y).abs() < f32::EPSILON
    }

    use config::border;

    let outer_radius = radius + thickness;
    let (width, height) = (pixels.width(), pixels.height());

    // If radius or thickness is too large, the function won't work as intended, so we have to check that the circles won't overlap
    if !(outer_radius < width / 2 && outer_radius < height / 2) {
        return;
    }

    for y in rect.top_left.1 .. rect.top_left.1 + outer_radius {
        for x in rect.top_left.0 .. rect.top_left.0 + outer_radius {
            let t_inner = sample_point((x, y), (rect.top_left.0 + outer_radius.saturating_sub(1), rect.top_left.1 + outer_radius.saturating_sub(1)), radius, border::ANTIALIASING_SAMPLES);
            let t_outer = sample_point((x, y), (rect.top_left.0 + outer_radius.saturating_sub(1), rect.top_left.1 + outer_radius.saturating_sub(1)), outer_radius, border::ANTIALIASING_SAMPLES);

            if float_eq(t_inner, 1.0) && float_eq(t_outer, 1.0) {
                continue;
            }

            if 0.0 < t_inner && t_inner < 1.0 {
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
            let t_inner = sample_point((x, y), (rect.bottom_right.0.saturating_sub(outer_radius), rect.top_left.1 + outer_radius.saturating_sub(1)), radius, border::ANTIALIASING_SAMPLES);
            let t_outer = sample_point((x, y), (rect.bottom_right.0.saturating_sub(outer_radius), rect.top_left.1 + outer_radius.saturating_sub(1)), outer_radius, border::ANTIALIASING_SAMPLES);

            if float_eq(t_inner, 1.0) && float_eq(t_outer, 1.0) {
                continue;
            }

            if 0.0 < t_inner && t_inner < 1.0 {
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
            let t_inner = sample_point((x, y), (rect.top_left.0 + outer_radius.saturating_sub(1), rect.bottom_right.1.saturating_sub(outer_radius)), radius, border::ANTIALIASING_SAMPLES);
            let t_outer = sample_point((x, y), (rect.top_left.0 + outer_radius.saturating_sub(1), rect.bottom_right.1.saturating_sub(outer_radius)), outer_radius, border::ANTIALIASING_SAMPLES);

            if float_eq(t_inner, 1.0) && float_eq(t_outer, 1.0) {
                continue;
            }

            if 0.0 < t_inner && t_inner < 1.0 {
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
            let t_inner = sample_point((x, y), (rect.bottom_right.0.saturating_sub(outer_radius), rect.bottom_right.1.saturating_sub(outer_radius)), radius, border::ANTIALIASING_SAMPLES);
            let t_outer = sample_point((x, y), (rect.bottom_right.0.saturating_sub(outer_radius), rect.bottom_right.1.saturating_sub(outer_radius)), outer_radius, border::ANTIALIASING_SAMPLES);

            if float_eq(t_inner, 1.0) && float_eq(t_outer, 1.0) {
                continue;
            }

            if 0.0 < t_inner && t_inner < 1.0 {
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
fn draw_bubble_rounding(pixels: &mut Pixels, rect: &Rectangle, radius: usize, inside_color: Color, outside_color: Color) {
    use config::workspaces;

    let (width, height) = (pixels.width(), pixels.height());

    // If radius or thickness is too large, the function won't work as intended, so we have to check that the circles won't overlap
    if !(radius < width / 2 && radius < height / 2) {
        return;
    }

    for y in rect.top_left.1 .. rect.top_left.1 + radius {
        for x in rect.top_left.0 .. rect.top_left.0 + radius {
            let t = sample_point((x, y), (rect.top_left.0 + radius.saturating_sub(1), rect.top_left.1 + radius.saturating_sub(1)), radius, workspaces::ANTIALIASING_SAMPLES);
            let color = Color::lerp(outside_color, inside_color, t);
            pixels.set(x, y, color);
        }
    }

    for y in rect.top_left.1 .. rect.top_left.1 + radius {
        for x in rect.bottom_right.0 - radius .. rect.bottom_right.0 {
            let t = sample_point((x, y), (rect.bottom_right.0.saturating_sub(radius), rect.top_left.1 + radius.saturating_sub(1)), radius, workspaces::ANTIALIASING_SAMPLES);
            let color = Color::lerp(outside_color, inside_color, t);
            pixels.set(x, y, color);
        }
    }

    for y in rect.bottom_right.1 - radius .. rect.bottom_right.1 {
        for x in rect.top_left.0 .. rect.top_left.0 + radius {
            let t = sample_point((x, y), (rect.top_left.0 + radius.saturating_sub(1), rect.bottom_right.1.saturating_sub(radius)), radius, workspaces::ANTIALIASING_SAMPLES);
            let color = Color::lerp(outside_color, inside_color, t);
            pixels.set(x, y, color);
        }
    }

    for y in rect.bottom_right.1 - radius .. rect.bottom_right.1 {
        for x in rect.bottom_right.0 - radius .. rect.bottom_right.0 {
            let t = sample_point((x, y), (rect.bottom_right.0.saturating_sub(radius), rect.bottom_right.1.saturating_sub(radius)), radius, workspaces::ANTIALIASING_SAMPLES);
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
fn draw_bubble(pixels: &mut Pixels, rect: &Rectangle, radius: usize, (inside_color, outside_color): (Color, Color)) {
    // Draw the initial rectangle for the bubble
    draw_rect(pixels, rect, inside_color);
    // Round the corners of the bubble
    draw_bubble_rounding(pixels, rect, radius, inside_color, outside_color);
}

/// Draws the stat texts in the order time, power, then volume from left to right
/// to a pixel buffer. Returns the widths in pixels of each of the stat texts.
/// # Arguments
///
/// * `state` - The state for each of the stat texts.
/// * `pixels` - A mutable reference to the pixel buffer to draw the stat texts onto.
/// # Returns
///
/// * `(usize, usize, usize)` - The width in pixels of the time text, then the power
///   text, then the volume text.
pub fn draw_stats(state: &State, pixels: &mut Pixels) -> (usize, usize, usize) {
    use config::{padding, colors};

    let y_coord: usize = padding::SIDES.top;

    let time_x_relative = 0;
    let power_x_relative = time_x_relative + state.time.2 + padding::TEXT;
    let volume_x_relative = power_x_relative + state.power.2 + padding::TEXT;

    // Logic to make sure that the stats text is centered even if the workspaces take up more space
    let width = (volume_x_relative + state.volume.2).saturating_sub(time_x_relative);
    let width_difference = state.display_width.saturating_sub(padding::SIDES.left).saturating_sub(padding::SIDES.right).saturating_sub(width);
    let offset = padding::SIDES.left + width_difference / 2;

    let time_x_coord = offset + time_x_relative;
    let power_x_coord = offset + power_x_relative;
    let volume_x_coord = offset + volume_x_relative;

    let time_width = draw_text(&state.font, pixels, (time_x_coord, y_coord), &state.time.0, state.time.1, colors::BACKGROUND);
    let power_width = draw_text(&state.font, pixels, (power_x_coord, y_coord), &state.power.0, state.power.1, colors::BACKGROUND);
    let volume_width = draw_text(&state.font, pixels, (volume_x_coord, y_coord), &state.volume.0, state.volume.1, colors::BACKGROUND);

    (time_width, power_width, volume_width)
}

/// Draws the workspace bubbles to a pixel buffer.
/// # Arguments
///
/// * `pixels` - A mutable reference to the pixel buffer to draw the workspace bubbles onto.
/// * `workspaces` - A slice of `WorkspaceStates` of length `crate::config::COUNT`
///   representing the states of the relevant workspaces
pub fn draw_workspace_bubbles(pixels: &mut Pixels, workspaces: &[WorkspaceState]) {
    use config::{font, padding, workspaces, colors};

    let y_coord: usize = padding::SIDES.top + font::FONT_SIZE as usize + padding::ROWS;
    let width = pixels.width();

    for (index, workspace) in workspaces.iter().enumerate() {
        let x_coord: usize = (width as f32 / 2.0 + (index as f32 - workspaces::COUNT as f32 / 2.0) * (workspaces::BUBBLE_WIDTH + padding::WORKSPACE_BUBBLES) as f32) as usize;

        let color = match workspace {
            WorkspaceState::Active => colors::WORKSPACE_ACTIVE,
            WorkspaceState::Inactive => colors::WORKSPACE_INACTIVE,
            WorkspaceState::Empty => colors::WORKSPACE_EMPTY,
        };

        let rect = Rectangle {
            top_left: (x_coord, y_coord),
            bottom_right: (x_coord + workspaces::BUBBLE_WIDTH, y_coord + workspaces::BUBBLE_HEIGHT),
        };

        draw_bubble(pixels, &rect, workspaces::BUBBLE_RADIUS, (color, colors::BACKGROUND));
    }
}

/// Draws the display, the border, the stat texts, and the workspace bubbles to a
/// pixel buffer. Returns the widths in pixels of each of the stat texts.
/// # Arguments
///
/// * `state` - A reference to the state containing stat and font information.
/// * `pixels` - A mutable reference to the pixel buffer to draw everything onto.
pub fn draw_display(state: &State, pixels: &mut Pixels) -> (usize, usize, usize) {
    use config::{colors, border};

    let display = Rectangle {
        top_left: (0, 0),
        bottom_right: (state.display_width, state.display_height),
    };

    // Fill the display
    draw_rect(pixels, &display, colors::BACKGROUND);
    // Draw the initial rectangular border
    draw_border(pixels, border::THICKNESS, colors::BORDER);
    // Round the corners of the border
    draw_border_rounding(pixels, &display, border::RADIUS, border::THICKNESS, (colors::BACKGROUND, colors::BORDER, colors::TRANSPARENT));
    // Draw the workspace bubbles
    draw_workspace_bubbles(pixels, &state.workspaces);
    // Draw the stats (time, volume, and power)
    draw_stats(state, pixels)
}
