use crate::{
    misc_types::Color,
    client::{Anchor, Layer, Margins},
};

pub const TRANSPARENT: Color = Color(0x00000000); // Used for drawing the display when it's not visible

pub const BACKGROUND_OPACITY: u32 = 0xE8 << 24; // << 24 is so that it aligns properly with the colors

// These colors are for the everforest color scheme
pub const RED             : Color = Color(0xE67E80 + BACKGROUND_OPACITY);
pub const BLUE            : Color = Color(0x7FBBB3 + BACKGROUND_OPACITY); // The color for the active workspace
pub const PURPLE          : Color = Color(0xD699B6 + BACKGROUND_OPACITY);
pub const AQUA            : Color = Color(0x83C092 + BACKGROUND_OPACITY);
pub const BACKGROUND0     : Color = Color(0x2D353B + BACKGROUND_OPACITY); // The main background color
pub const BACKGROUND1     : Color = Color(0x343F44 + BACKGROUND_OPACITY); // The border color
pub const BACKGROUND2     : Color = Color(0x3D484D + BACKGROUND_OPACITY); // The color for inactive workspaces without any windows
pub const BACKGROUND_BLUE : Color = Color(0x3A515D + BACKGROUND_OPACITY); // The color for inactive workspaces with windows

pub const BORDER_RADIUS : usize = 35; // The radius of the rounding at the display's corners
pub const BORDER_THICKNESS : usize = 1; // The thickness of the border

pub const DISPLAYED_WORKSPACES: usize = 4;
pub const WORKSPACE_BUBBLE_WIDTH: usize = 35;
pub const WORKSPACE_BUBBLE_HEIGHT: usize = 20;
pub const WORKSPACE_BUBBLE_RADIUS: usize = 10;
pub const WORKSPACE_BUBBLE_PADDING: usize = 5;

// Window settings
pub const WIDTH:  u32 = 300;
pub const HEIGHT: u32 = 80;
pub const TITLE: &str = "Stat Display";
pub const ANCHOR: Anchor = Anchor { top: true, right: true, left: false, bottom: false };
pub const LAYER: Layer = Layer::Top; // This should put it above most other things. If there are issues, try Layer::Overlay
pub const MARGINS: Margins = Margins { top: 10, right: 10, left: 0, bottom: 0 };

// Font used to display the time, volume, and power
pub const FONT: &str = "../JetBrainsMonoNerdFont-Bold.ttf";
pub const FONT_SIZE: u32 = 19;
pub const LETTER_SPACING: usize = 2;

/// Format the time output from the get_time function as a nice-looking string
pub fn format_time(time: (u8, u8)) -> String {
    // Magic modular fuckery to make the hour between 1 and 12 instead of 0 and 11
    let hour = ((time.0 as i32 - 1) % 12 - 1) as u8;

    let is_am = time.0 < 12;
    let am_pm_string = if is_am { "AM" } else { "PM" };

    let minute = time.1;

    // The :02 makes sure that the minute is padded with a leading 0 if it's less than 10
    format!("{}:{:02} {} ", hour, minute, am_pm_string)
}

/// Format the volume output from the get_volume function as a nice-looking string
pub fn format_volume((volume, unmuted): (u8, bool)) -> String {
    if unmuted {
        let symbol = if volume < 50 { "" } else { "" };
        format!("{}% {}", volume, symbol)
    } else {
        format!("{}% ", volume)
    }
}

/// Format the power output from the get_power function as a nice-looking string
pub fn format_power((power, charging): (u8, bool)) -> String {
    let default_icons = vec!["󰂎", "󰁺", "󰁻", "󰁼", "󰁽", "󰁾", "󰁿", "󰂀", "󰂁", "󰂂", "󰁹"];
    let charging_icons = vec!["󰢟", "󰢜", "󰂆", "󰂇", "󰂈", "󰢝", "󰂉", "󰢞", "󰂊", "󰂋", "󰂅"];

    let percentage = f32::from(power) / 100.0;
    let icons = if charging { charging_icons } else { default_icons };
    let index = u8::min((percentage * 10.0) as u8, 10);
    format!("{}% {}", power, icons[index as usize])
}

/// Outputs a certain color for the time text based on the time
pub const fn color_time(_time: (u8, u8)) -> Color {
    BLUE
}

/// Outputs a certain color for the volume text based on the volume
pub const fn color_volume((_volume, _unmuted): (u8, bool)) -> Color {
    PURPLE
}

/// Outputs a certain color for the power text based on the power
pub const fn color_power((power, _charging): (u8, bool)) -> Color {
    if power < 20 { RED } else { AQUA }
}
