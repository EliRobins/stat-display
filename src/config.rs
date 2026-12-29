use crate::client::Color;

// Colors
pub mod colors {
    use crate::client::Color;

    pub const TRANSPARENT: Color = Color::new(0, 0, 0, 0); // Used for drawing the display when it's not visible

    pub const BACKGROUND_OPACITY: u8 = 232;
    pub const FOREGROUND_OPACITY: u8 = 255;

    pub const BACKGROUND : Color = Color::new(45, 53, 59, BACKGROUND_OPACITY);
    pub const BORDER     : Color = Color::new(52, 63, 68, BACKGROUND_OPACITY);

    pub const WORKSPACE_ACTIVE   : Color = Color::new(127, 187, 179, FOREGROUND_OPACITY);
    pub const WORKSPACE_INACTIVE : Color = Color::new(58, 81, 93, FOREGROUND_OPACITY);
    pub const WORKSPACE_EMPTY    : Color = Color::new(61, 72, 77, FOREGROUND_OPACITY);

    pub const TIME        : Color = Color::new(127, 187, 179, FOREGROUND_OPACITY);
    pub const VOLUME      : Color = Color::new(214, 153, 182, FOREGROUND_OPACITY);
    pub const POWER_FULL  : Color = Color::new(131, 192, 146, FOREGROUND_OPACITY);
    pub const POWER_EMPTY : Color = Color::new(230, 126, 128, FOREGROUND_OPACITY);
}

// Padding config
pub mod padding {
    use crate::misc_types::Padding;

    pub const SIDES: Padding = Padding { top: 15, bottom: 15, left: 22, right: 22 };
    pub const ROWS: usize = 15;
    pub const TEXT: usize = 18;
    pub const WORKSPACE_BUBBLES: usize = 5;
}

// Border config
pub mod border {
    pub const RADIUS: usize = 30; // The radius of the rounding at the display's corners
    pub const THICKNESS: usize = 2; // The thickness of the border
    pub const ANTIALIASING_SAMPLES: usize = 4; // This should really be greater than 0
}

// Workspace bubble config
pub mod workspaces {
    pub const COUNT: usize = 4;
    pub const BUBBLE_RADIUS: usize = 10;
    pub const BUBBLE_WIDTH: usize = 35;
    pub const BUBBLE_HEIGHT: usize = 20;
    pub const ANTIALIASING_SAMPLES: usize = 4; // This should really be greater than 0
}

// Window settings
pub mod display {
    use crate::client::{Anchor, Layer, Margins};

    pub const TITLE: &str = "Stat Display";
    pub const ANCHOR: Anchor = Anchor { top: true, right: true, left: false, bottom: false };
    pub const LAYER: Layer = Layer::Top; // This should put it above most other things. If there are issues, try Layer::Overlay
    pub const MARGINS: Margins = Margins { top: 10, right: 10, left: 10, bottom: 10 };
}

// Timer intervals
pub mod intervals {
    pub const WORKSPACES: f64 = 0.05;
    pub const TIME: f64 = 1.0;
    pub const VOLUME: f64 = 0.05;
    pub const POWER: f64 = 3.0;
}

pub mod font {
    // Font used to display the time, volume, and power
    pub const FONT: &[u8] = include_bytes!("../JetBrainsMonoNerdFont-Bold.ttf");
    pub const FONT_SIZE: u32 = 18;
    pub const LETTER_SPACING: usize = 2;
    pub const SPACE_WIDTH: usize = 5;
}

/// Formats the time output from the get_time function.
pub fn format_time(time: (u8, u8)) -> String {
    // Making the hour show 12 correctly instead of 0
    let hour = if !time.0.is_multiple_of(12) { time.0 % 12 } else { 12 };

    let is_am = time.0 < 12;
    let am_pm_string = if is_am { "AM" } else { "PM" };

    let minute = time.1;

    // Each icon corresponds to a different hour of the day, from 1-12 (corresponding to indices 0-11)
    let icons = [ "󱑋", "󱑌", "󱑍", "󱑎", "󱑏", "󱑐", "󱑑", "󱑒", "󱑓", "󱑔", "󱑕", "󱑖" ];

    // The :02 makes sure that the minute is padded with a leading 0 if it's less than 10
    format!("{}:{:02} {} {}", hour, minute, am_pm_string, icons[usize::from(hour - 1)])
}

/// Formats the volume output from the get_volume function.
pub fn format_volume((volume, unmuted): (u8, bool)) -> String {
    if unmuted {
        let icon = match volume {
            0 => "",
            vol if vol <= 33 => "",
            vol if vol <= 67 => "", // 67
            _ => "",
        };
        format!("{}% {}", volume, icon)
    } else {
        format!("{}% ", volume)
    }
}

/// Formats the power output from the get_power function.
pub fn format_power((power, charging): (u8, bool)) -> String {
    let default_icons = vec!["󰂎", "󰁺", "󰁻", "󰁼", "󰁽", "󰁾", "󰁿", "󰂀", "󰂁", "󰂂", "󰁹"];
    let charging_icons = vec!["󰢟", "󰢜", "󰂆", "󰂇", "󰂈", "󰢝", "󰂉", "󰢞", "󰂊", "󰂋", "󰂅"];

    // Select the list of icons to use based on whether or not the battery is charging
    let icons = if charging { charging_icons } else { default_icons };

    // Determine the correct list index based on the percentage
    let index = usize::min(power as usize / 10, 10);

    format!("{}% {}", power, icons[index])
}

/// Outputs the correct color for the time text.
pub const fn color_time(_: (u8, u8)) -> Color {
    colors::TIME
}

/// Outputs the correct color for the volume text.
pub const fn color_volume((_, _): (u8, bool)) -> Color {
    colors::VOLUME
}

/// Outputs a certain color for the power text based on the current power.
pub const fn color_power((power, _): (u8, bool)) -> Color {
    Color::lerp(colors::POWER_EMPTY, colors::POWER_FULL, power as f32 / 100.0)
}
