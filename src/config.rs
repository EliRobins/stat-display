use crate::{
    misc_types::{Color, Padding},
    client::{Anchor, Layer, Margins},
};

pub const TRANSPARENT: Color = Color(0x00000000); // Used for drawing the display when it's not visible
                                                  //
// << 24 is so that it aligns properly with the colors
pub const BACKGROUND_OPACITY: u32 = 0xE8 << 24;
pub const FOREGROUND_OPACITY: u32 = 0xFF << 24;

macro_rules! bg_color {
    ( $color: expr ) => {
        Color($color + BACKGROUND_OPACITY)
    }
}

macro_rules! fg_color {
    ( $color: expr ) => {
        Color($color + FOREGROUND_OPACITY)
    }
}

// Colors
pub const BACKGROUND_COLOR : Color = bg_color!(0x2D353B);
pub const BORDER_COLOR     : Color = bg_color!(0x343F44);

pub const WORKSPACE_ACTIVE_COLOR   : Color = fg_color!(0x7FBBB3);
pub const WORKSPACE_INACTIVE_COLOR : Color = fg_color!(0x3A515D);
pub const WORKSPACE_EMPTY_COLOR    : Color = fg_color!(0x3D484D);

pub const TIME_COLOR        : Color = fg_color!(0x7FBBB3);
pub const VOLUME_COLOR      : Color = fg_color!(0xD699B6);
pub const POWER_FULL_COLOR  : Color = fg_color!(0x83C092);
pub const POWER_EMPTY_COLOR : Color = fg_color!(0xE67E80);

// Layout config
pub const PADDING: Padding = Padding { top: 15, bottom: 15, left: 22, right: 22 };
pub const ROW_PADDING: usize = 15;
pub const TEXT_PADDING: usize = 20;
pub const WORKSPACE_BUBBLE_PADDING: usize = 5;
pub const WORKSPACE_BUBBLE_WIDTH: usize = 35;
pub const WORKSPACE_BUBBLE_HEIGHT: usize = 20;

// Border config
pub const BORDER_RADIUS    : usize = 30; // The radius of the rounding at the display's corners
pub const BORDER_THICKNESS : usize = 2; // The thickness of the border

// Workspace bubble config
pub const NUM_WORKSPACES: usize = 4;
pub const WORKSPACE_BUBBLE_RADIUS: usize = 10;
pub const ANTIALIASING_SAMPLES: usize = 4; // This should really be greater than 0

// Window settings
pub const TITLE: &str = "Stat Display";
pub const ANCHOR: Anchor = Anchor { top: true, right: true, left: false, bottom: false };
pub const LAYER: Layer = Layer::Top; // This should put it above most other things. If there are issues, try Layer::Overlay
pub const MARGINS: Margins = Margins { top: 10, right: 10, left: 10, bottom: 10 };

// Timer intervals
pub const WORKSPACES_INTERVAL: f64 = 0.05;
pub const TIME_INTERVAL: f64 = 1.0;
pub const VOLUME_INTERVAL: f64 = 0.05;
pub const POWER_INTERVAL: f64 = 3.0;

// Font used to display the time, volume, and power
pub const FONT: &[u8] = include_bytes!("../JetBrainsMonoNerdFont-Bold.ttf");
pub const FONT_SIZE: u32 = 18;
pub const LETTER_SPACING: usize = 2;
pub const SPACE_WIDTH: usize = 5;

/// Format the time output from the get_time function as a nice-looking string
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

/// Format the volume output from the get_volume function as a nice-looking string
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

/// Format the power output from the get_power function as a nice-looking string
pub fn format_power((power, charging): (u8, bool)) -> String {
    let default_icons = vec!["󰂎", "󰁺", "󰁻", "󰁼", "󰁽", "󰁾", "󰁿", "󰂀", "󰂁", "󰂂", "󰁹"];
    let charging_icons = vec!["󰢟", "󰢜", "󰂆", "󰂇", "󰂈", "󰢝", "󰂉", "󰢞", "󰂊", "󰂋", "󰂅"];

    // Select the list of icons to use based on whether or not the battery is charging
    let icons = if charging { charging_icons } else { default_icons };

    // Determine the correct list index based on the percentage
    let index = usize::min(power as usize / 10, 10);

    format!("{}% {}", power, icons[index])
}

/// Outputs the right color for the time text
pub const fn color_time(_: (u8, u8)) -> Color {
    TIME_COLOR
}

/// Outputs the right color for the volume text
pub const fn color_volume((_, _): (u8, bool)) -> Color {
    VOLUME_COLOR
}

/// Outputs a certain color for the power text based on the power
pub const fn color_power((power, _): (u8, bool)) -> Color {
    Color::lerp(POWER_EMPTY_COLOR, POWER_FULL_COLOR, power as f32 / 100.0)
}
