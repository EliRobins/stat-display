mod client;
mod config;
mod stats;
mod time_machine;
mod state;
mod misc_types;

use state::State;
use misc_types::{Rectangle, Pixels, WorkspaceState};

// This needs to be implemented here so that we can use the State struct (casted from a void *)
// Sorry for all the unsafe code but I can't be bothered to make a proper safe wrapper
// TODO: make a safe wrapper lol
fn render_pixels(pixels: Pixels, state: *mut State) {
    let (width, height) = (unsafe { (*pixels)[0].len() }, pixels.len());

    unsafe {
        (*state).display_width = width;
        (*state).display_height = height;
    }

    let shown = unsafe {
        (*state).shown
    };

    if shown {
        unsafe {
            (*state).new_widths = Some((*state).draw_display(pixels));
        }
    } else {
        let display = Rectangle {
            top_left: (0, 0),
            bottom_right: (width, height),
        };

        unsafe {
            (*state).draw_rect(pixels, display, config::TRANSPARENT);
        }
    }
}

fn main() -> stats::Result<()> {
    use client::{ClientState, SurfaceConfig, Interactivity};
    use stats::{get_workspaces, get_time, get_power, get_volume};
    use config::{format_time, format_power, format_volume, color_time, color_power, color_volume};
    use time_machine::TimeMachine;
    use std::{
        sync::mpsc::channel,
        thread,
    };
    use signal_hook::{
        consts::signal,
        iterator::Signals,
    };

    let mut state = State::new();

    let config = SurfaceConfig {
        width: state.get_desired_width() as u32, height: state.get_desired_height() as u32,
        title: String::from(config::TITLE),
        anchor: config::ANCHOR,
        layer: config::LAYER,
        margins: config::MARGINS,
        interactivity: Interactivity::None, // I can't see a reason this would ever need to be changed
    };
    // Initialize the client state based on our config, giving it a reference to
    // state so that we can access it later in the render_pixels function.
    let client_state = ClientState::init(config, &mut state);

    let mut time_machine = TimeMachine::new(config::WORKSPACES_INTERVAL, config::TIME_INTERVAL, config::VOLUME_INTERVAL, config::POWER_INTERVAL);

    // Create a new signal receiver to process the SIGUSR1 signal
    let mut signals = Signals::new([signal::SIGUSR1]).expect("signal creation should work");
    let handle = signals.handle();
    // Open a channel to send when the signal is received
    let (tx, rx) = channel();
    thread::spawn(move || {
        for signal in signals.forever() {
            match signal {
                // Sending the unit type to represent that SIGUSR1 was received
                signal::SIGUSR1 => tx.send(()).expect("Signal passing should work"),
                _ => unreachable!(),
            }
        }
    });

    while client_state.display_dispatch() {
        state.dt = client_state.get_dt();

        // If SIGUSR1 was received, toggle visibility
        if let Ok(()) = rx.try_recv() {
            state.shown = !state.shown;
        }

        if time_machine.tick_workspaces() {
            state.workspaces = match get_workspaces() {
                Ok(workspaces) => workspaces,
                Err(err) => {
                    eprintln!("ERROR GETTING WORKSPACES: {}", err);
                    let mut workspaces = Vec::new();
                    workspaces.resize_with(config::NUM_WORKSPACES, || WorkspaceState::Empty);
                    workspaces
                }
            };
        }

        if time_machine.tick_time() {
            let time = match get_time() {
                Ok(t) => t,
                Err(err) => {
                    eprintln!("ERROR GETTING TIME: {}", err);
                    (0, 0)
                }
            };
            let formatted_time = format_time(time);
            let time_width = state.get_text_width(&formatted_time);
            state.time = (formatted_time, color_time(time), time_width);
        }

        if time_machine.tick_power() {
            let power = match get_power() {
                Ok(pow) => pow,
                Err(err) => {
                    eprintln!("ERROR GETTING POWER: {}", err);
                    (0, false)
                },
            };
            let formatted_power = format_power(power);
            let power_width = state.get_text_width(&formatted_power);
            state.power = (formatted_power, color_power(power), power_width);
        }

        if time_machine.tick_volume() {
            let volume = match get_volume() {
                Ok(vol) => vol,
                Err(err) => {
                    eprintln!("ERROR GETTING VOLUME: {}", err);
                    (0, false)
                }
            };
            let formatted_volume = format_volume(volume);
            let volume_width = state.get_text_width(&formatted_volume);
            state.volume = (formatted_volume, color_volume(volume), volume_width);
        }

        if let Some(new_widths) = state.new_widths {
            state.time.2 = new_widths.0;
            state.power.2 = new_widths.1;
            state.volume.2 = new_widths.2;

            let desired_width = state.get_desired_width();

            // We don't need to change the height since it doesn't
            // depend on anything that changes while running it
            client_state.set_size(desired_width as u32, state.display_height as u32);

            state.new_widths = None;
        }
    }

    // This is probably important, the documentation said to do it
    handle.close();

    Ok(())
}
