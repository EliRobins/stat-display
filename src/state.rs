use crate::{
    misc_types::WorkspaceState,
    config,
};
use wayland_client::Color;
use fontdue::{Font, FontSettings};

/// Represents the state of the display.
#[derive(Clone, Debug, Hash)]
pub struct State {
    pub display_width: usize,
    pub display_height: usize,
    pub shown: bool,
    pub font: Font,
    pub workspaces: Vec<WorkspaceState>,
    // Stores the string, color, and text width instead of the actual value for efficiency
    pub time: (String, Color, usize, (u8, u8)),
    pub power: (String, Color, usize, (u8, bool)),
    pub volume: (String, Color, usize, (u8, bool)),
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
    /// * For the `workspaces` field, the default failure value is a `Vec<WorkspaceState>`
    ///   filled with `WorkspaceState::Empty`
    /// * For the `time` field, the default failure value is `(0, 0)`, which corresponds
    ///   to 12:00 AM.
    /// * For the `power` field, the default failure value is `(0, false)`, which
    ///   corresponds to a non-charging battery at 0% charge
    /// * For the `volume` field, the default failure value is `(0, false)`, which
    ///   corresponds to a muted speaker at 0% volume
    pub fn new() -> Self {
        use crate::{
            config::{workspaces, font},
            stats, drawing,
        };

        let font_settings = FontSettings::default();
        let font = Font::from_bytes(font::FONT, font_settings).expect("font file should parse correctly");

        // Initially fill the workspaces with WorkspaceState::Empty
        let workspaces = match stats::workspaces() {
            Ok(workspaces) => workspaces,
            Err(err) => {
                eprintln!("ERROR GETTING WORKSPACES (initializing): {err}");
                let mut workspaces = Vec::new();
                workspaces.resize_with(workspaces::COUNT, || WorkspaceState::Empty);
                workspaces
            }
        };

        let time = match stats::time() {
            Ok(t) => t,
            Err(err) => {
                eprintln!("ERROR GETTING TIME (initializing): {err}");
                (0, 0)
            }
        };
        let formatted_time = config::format_time(time);
        let time_width = drawing::text_width(&font, &formatted_time);
        let time_info = (formatted_time, config::color_time(time), time_width, time);

        let power = match stats::power() {
            Ok(pow) => pow,
            Err(err) => {
                eprintln!("ERROR GETTING POWER (initializing): {err}");
                (0, false)
            },
        };
        let formatted_power = config::format_power(power);
        let power_width = drawing::text_width(&font, &formatted_power);
        let power_info = (formatted_power, config::color_power(power), power_width, power);

        let volume = match stats::volume() {
            Ok(vol) => vol,
            Err(err) => {
                eprintln!("ERROR GETTING VOLUME (initializing): {err}");
                (0, false)
            }
        };

        let formatted_volume = config::format_volume(volume);
        let volume_width = drawing::text_width(&font, &formatted_volume);
        let volume_info = (formatted_volume, config::color_volume(volume), volume_width, volume);


        Self {
            // These will both be set in the render_pixels function
            display_width: 0,
            display_height: 0,
            // Start the display as shown, instead of being hidden by default
            shown: true,
            font,
            workspaces,
            time: time_info,
            power: power_info,
            volume: volume_info,
        }
    }

    /// Sets the `workspaces` field of a `State`.
    /// # Returns
    ///
    /// * `bool` - Whether or not the workspaces vector was changed.
    pub fn set_workspaces(&mut self) -> bool {
        use crate::{
            config::workspaces,
            stats,
        };

        match stats::workspaces() {
            Ok(workspaces) => {
                if workspaces == self.workspaces {
                    false
                } else {
                    self.workspaces = workspaces;
                    true
                }
            },
            Err(err) => {
                eprintln!("ERROR GETTING WORKSPACES: {err}");
                let mut workspaces = Vec::new();
                workspaces.resize_with(workspaces::COUNT, || WorkspaceState::Empty);
                self.workspaces = workspaces;
                false
            }
        }
    }

    /// Sets the `time` field of a `State`.
    /// # Returns
    /// 
    /// * `bool` - Whether or not the stored `time` was changed.
    pub fn set_time(&mut self) -> bool {
        use crate::{stats, drawing};

        let time = match stats::time() {
            Ok(t) => t,
            Err(err) => {
                eprintln!("ERROR GETTING TIME (initializing): {err}");
                (0, 0)
            }
        };

        if time == self.time.3 {
            false
        } else {
            let formatted_time = config::format_time(time);
            let time_width = drawing::text_width(&self.font, &formatted_time);
            self.time = (formatted_time, config::color_time(time), time_width, time);
            true
        }
    }

    /// Sets the `power` field of a `State`.
    /// # Returns
    ///
    /// * `bool` - Whether or not the stored `power` was changed.
    pub fn set_power(&mut self) -> bool {
        use crate::{stats, drawing};

        let power = match stats::power() {
            Ok(pow) => pow,
            Err(err) => {
                eprintln!("ERROR GETTING POWER (initializing): {err}");
                (0, false)
            },
        };

        if power == self.power.3 {
            false
        } else {
            let formatted_power = config::format_power(power);
            let power_width = drawing::text_width(&self.font, &formatted_power);
            self.power = (formatted_power, config::color_power(power), power_width, power);
            true
        }
    }

    /// Sets the `volume` field of a `State`.
    /// # Returns
    ///
    /// * `bool` - Whether or not the stored `volume` was changed.
    pub fn set_volume(&mut self) -> bool {
        use crate::{stats, drawing};

        let volume = match stats::volume() {
            Ok(vol) => vol,
            Err(err) => {
                eprintln!("ERROR GETTING VOLUME (initializing): {err}");
                (0, false)
            }
        };

        if volume == self.volume.3 {
            false
        } else {
            let formatted_volume = config::format_volume(volume);
            let volume_width = drawing::text_width(&self.font, &formatted_volume);
            self.volume = (formatted_volume, config::color_volume(volume), volume_width, volume);
            true
        }
    }

    /// Returns the width in pixels that the display should take up based on its padding,
    /// workspace bubbles, and stat texts.
    /// # Returns
    ///
    /// * `usize` - The width in pixels that the display should take up.
    pub fn desired_width(&self) -> usize {
        use config::{padding, workspaces};

        let sides = padding::SIDES.left + padding::SIDES.right;
        let time_text = self.time.2;
        let power_text = self.power.2;
        let volume_text = self.volume.2;
        let bubbles = workspaces::BUBBLE_WIDTH * workspaces::COUNT + padding::WORKSPACE_BUBBLES * (workspaces::COUNT.saturating_sub(1));
        let text_padding = padding::TEXT * 2;

        sides + usize::max(time_text + power_text + volume_text + text_padding, bubbles)
    }

    /// Returns the height in pixels that the display should take up based on its padding,
    /// workspace bubbles, and stat texts.
    /// # Returns
    ///
    /// * `usize` - The height in pixels that the display should take up.
    pub const fn desired_height() -> usize {
        use config::{padding, font, workspaces};

        let sides = padding::SIDES.top + padding::SIDES.bottom;
        let text = font::FONT_SIZE as usize;
        let row_padding = padding::ROWS;
        let bubbles = workspaces::BUBBLE_HEIGHT;

        sides + text + row_padding + bubbles
    }
}
