use crate::{config, WorkspaceState};
use time::OffsetDateTime;
use std::{
    process::Command,
    fmt, error,
};

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum Location {
    ActiveWorkspace,
    Workspaces,
    Time,
    Power,
    Volume,
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let text = match self {
            Self::ActiveWorkspace => "active workspace",
            Self::Workspaces => "workspaces",
            Self::Time => "time",
            Self::Power => "power",
            Self::Volume => "volume",
        };

        write!(f, "{}", text)
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum Error {
    CommandFailed(Location),
    InvalidUTF8(Location),
    ParsingFailed(Location),
}

pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            let text = match self {
                Self::CommandFailed(location) => format!("command failed at {}", location),
                Self::InvalidUTF8(location) => format!("invalid utf-8 at {}", location),
                Self::ParsingFailed(location) => format!("parsing failed at {}", location),
            };

            write!(f, "{}", text)
        }
}

impl error::Error for Error {}

/// Get the workspace the currently active. This is one-indexed
fn get_active_workspace() -> Result<usize> {
    use Location::ActiveWorkspace;

    // Spawn a new hyprctl command
    let mut hyprctl = Command::new("hyprctl");
    // Get information about the active workspace in a somewhat convenient format
    hyprctl.args(["activeworkspace"]);
    let output_bytes = hyprctl.output().map_err(|_| Error::CommandFailed(ActiveWorkspace))?.stdout;
    let output_string = String::from_utf8(output_bytes).map_err(|_| Error::InvalidUTF8(ActiveWorkspace))?;
    // Get the second thing on the first line (should be in the format "workspace # (#) ...")
    let num = output_string.split(' ').nth(1).ok_or(Error::ParsingFailed(ActiveWorkspace))?;
    // The number should be representable by a usize
    num.parse::<usize>().map_err(|_| Error::ParsingFailed(ActiveWorkspace))
}

/// Gets the active, inactive, and empty workspaces as a Result<Vec<WorkspaceState>>
pub fn get_workspaces() -> Result<Vec<WorkspaceState>> {
    use config::workspaces;
    use Location::Workspaces;

    let mut workspaces = Vec::new();
    // Initialize the workspaces vec as full of inactive and empty workspaces
    workspaces.resize_with(workspaces::COUNT, || WorkspaceState::Empty);

    // Spawn a new hyprctl command
    let mut hyprctl = Command::new("hyprctl");
    // Get a list of workspaces in a format we have to figure out how to deal with
    hyprctl.args(["workspaces"]);
    let output_bytes = hyprctl.output().map_err(|_| Error::CommandFailed(Workspaces))?.stdout;
    let output_string = String::from_utf8(output_bytes).map_err(|_| Error::InvalidUTF8(Workspaces))?;
    // Filter out the lines that are empty or begin with whitespace, since those are the ones that have the information we want
    let workspaces_lines = output_string.lines().filter(|line| !line.is_empty() && match line.chars().next() {
        Some(ch) => !ch.is_whitespace(),
        None => false,
    });
    // Get the second thing on each line (lines are in the format "workspace # (#) ...")
    let workspaces_nums = workspaces_lines.map(|line| line.split(' ').nth(1).ok_or(Error::ParsingFailed(Workspaces)));

    for num in workspaces_nums {
        // The number should be representable by a size
        let num = num?.parse::<usize>().map_err(|_| Error::ParsingFailed(Workspaces))?;
        // Since the workspace number is one-indexed, we need to subtract one, which we do carefully just in case
        if num.saturating_sub(1) < workspaces.len() {
            // If the workspace was outputted by the command, it is either the active workspace or inactive with windows
            // Since we'll set the active workspace later, we don't have to check repeatedly here
            workspaces[num.saturating_sub(1)] = WorkspaceState::Inactive;
        }
    }

    // Again, since this is one-indexed, we must subtract 1 (carefully)
    let active_workspace_index = get_active_workspace()?.saturating_sub(1);
    if active_workspace_index < workspaces.len() {
        workspaces[active_workspace_index] = WorkspaceState::Active;
    }

    Ok(workspaces)
}

/// Returns the local time in (hour, minute) form as a Result<(u8, u8)>
pub fn get_time() -> Result<(u8, u8)> {
    use Location::Time;

    // Get the local time
    let now = OffsetDateTime::now_local().map_err(|_| Error::CommandFailed(Time))?;
    Ok((now.hour(), now.minute()))
}

/// Returns the power in (percentage, is_charging) form as a Result<(u8, bool)>
pub fn get_power() -> Result<(u8, bool)> {
    use Location::Power;

    // Spawn a new upower command
    let mut upower = Command::new("upower");
    upower.args(["--battery"]);
    let output_bytes = upower.output().map_err(|_| Error::CommandFailed(Power))?.stdout;
    let output_string = String::from_utf8(output_bytes).map_err(|_| Error::InvalidUTF8(Power))?;
    let mut trimmed_lines = output_string.lines().map(|line| line.trim());

    // Get the first line that says the state (not sure if several lines might have this if there are several batteries)
    // This is cloned so that we can use it again to find the percentages
    let state_line = trimmed_lines.clone()
        .find(|line| line.split(' ').next() == Some("state:"))
        .ok_or(Error::ParsingFailed(Power))?;
    // Similarly, get the first line that says the percentage
    let percentage_line = trimmed_lines
        .find(|line| line.split(' ').next() == Some("percentage:"))
        .ok_or(Error::ParsingFailed(Power))?;

    // Get whether or not the battery is charging (line in format "   state:    S")
    let charging_text = state_line.split(' ')
        .filter(|word| !word.is_empty())
        .nth(1).ok_or(Error::ParsingFailed(Power))?;
    let is_charging = charging_text == "charging";

    // Get the battery percentage (line in format "    battery:   ###%")
    let percentage_text = percentage_line.split(' ')
        .filter(|word| !word.is_empty())
        .nth(1).ok_or(Error::ParsingFailed(Power))?;
    let percentage = percentage_text.split('%')
        .collect::<String>()
        .parse::<u8>().map_err(|_| Error::ParsingFailed(Power))?;

    Ok((percentage, is_charging))
}

/// Returns the volume in (percentage, is_unmuted) form as a Result<(u8, bool)>
pub fn get_volume() -> Result<(u8, bool)> {
    use Location::Volume;

    // Spawn a new wpctl command
    let mut wpctl = Command::new("wpctl");
    wpctl.args(["get-volume", "@DEFAULT_SINK@"]);
    let output_bytes = wpctl.output().map_err(|_| Error::CommandFailed(Volume))?.stdout;
    let output_string = String::from_utf8(output_bytes).map_err(|_| Error::InvalidUTF8(Volume))?;
    let volume_line = output_string.lines()
        .find(|line| line.trim().split(' ').next() == Some("Volume:"))
        .ok_or(Error::ParsingFailed(Volume))?;

    // Skipping the first word, which should be "Volume:" (string in format "Volume: #.## |[MUTED]|")
    let mut trimmed_words = volume_line
        .split(' ').map(|word| word.trim()).skip(1);

    // This should be a float between 0.0 and 1.0
    let volume = trimmed_words
        .next().ok_or(Error::ParsingFailed(Volume))?
        .parse::<f32>().map_err(|_| Error::ParsingFailed(Volume))?;
        
    // This should be between 0 and 100
    let percentage = (volume * 100.0) as u8;

    // Check if there isn't a "[MUTED]" at the end of the output
    let is_unmuted = trimmed_words.next().is_none();

    Ok((percentage, is_unmuted))
}
