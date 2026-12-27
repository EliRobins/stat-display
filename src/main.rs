mod client;
mod config;
mod stats;
mod time_machine;
mod state;
mod misc_types;

use state::State;
use misc_types::*;

// This needs to be implemented here so that we can use the State struct (casted from a void *)
// Sorry for all the unsafe code but I can't be bothered to make a proper safe wrapper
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
            (*state).draw_display(pixels);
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

    let config = SurfaceConfig {
        width: config::WIDTH, height: config::HEIGHT,
        title: String::from(config::TITLE),
        anchor: config::ANCHOR,
        layer: config::LAYER,
        margins: config::MARGINS,
        interactivity: Interactivity::None, // I can't see a reason this would ever need to be changed
    };

    let mut state = State::new();
    // Initialize the client state based on our config, giving it a reference to
    // state so that we can access it later in the render_pixels function.
    let client_state = ClientState::init(config, &mut state);

    let mut time_machine = TimeMachine::new(
        0.05 /* hyprland */,
        1.0 /* time */,
        0.05 /* volume */,
        3.0 /* power */,
   );

    // Create a new signal receiver to process the SIGUSR1 signal
    let mut signals = Signals::new(&[signal::SIGUSR1]).expect("signal creation should work");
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

    // Initialize everything properly
    state.workspaces = get_workspaces()?;
    let time = get_time()?;
    state.time = (format_time(time), color_time(time));
    let power = get_power()?;
    state.power = (format_power(power), color_power(power));
    let volume = get_volume()?;
    state.volume = (format_volume(volume), color_volume(volume));

    while client_state.display_dispatch() {
        if client_state.should_close() { break; }
        state.dt = client_state.get_dt();

        // If SIGUSR1 was received, toggle visibility
        if let Ok(()) = rx.try_recv() {
            state.shown = !state.shown;
        }

        if time_machine.tick_workspaces() {
            state.workspaces = get_workspaces()?;
        }

        if time_machine.tick_time() {
            let time = get_time()?;
            state.time = (format_time(time), color_time(time));
            // TODO remove later
            println!("Time: {}", state.time.0);
        }

        if time_machine.tick_power() {
            let power = get_power()?;
            state.power = (format_power(power), color_power(power));
            // TODO remove later
            println!("Power: {}", state.power.0);
        }

        if time_machine.tick_volume() {
            let volume = get_volume()?;
            state.volume = (format_volume(volume), color_volume(volume));
            // TODO remove later
            println!("Volume: {}", state.volume.0);
        }
    }

    // This is probably important, the documentation said to do it
    handle.close();

    Ok(())
}
