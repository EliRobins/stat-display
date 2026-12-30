#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::cast_sign_loss)]
#![allow(clippy::cast_possible_wrap)]

mod config;
mod stats;
mod time_machine;
mod state;
mod misc_types;

use state::State;
use misc_types::{Rectangle, WorkspaceState};
use wayland_client::Pixels;
use time_machine::TimeMachine;

fn render_pixels(pixels: &mut Pixels, state: &mut State) {
    use config::colors;

    state.display_width = pixels.width();
    state.display_height = pixels.height();

    if state.shown {
        state.new_widths = Some(state.draw_display(pixels));
    } else {
        let display = Rectangle {
            top_left: (0, 0),
            bottom_right: (state.display_width, state.display_height),
        };

        State::draw_rect(pixels, &display, colors::TRANSPARENT);
    }
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
enum UserSignal {
    SIGUSR1,
    SIGUSR2,
}

fn tick_stats(state: &mut State, time_machine: &mut TimeMachine) {
    use config::workspaces;

    if time_machine.tick_workspaces() {
        state.workspaces = match stats::workspaces() {
            Ok(workspaces) => workspaces,
            Err(err) => {
                eprintln!("ERROR GETTING WORKSPACES: {err}");
                let mut workspaces = Vec::new();
                workspaces.resize_with(workspaces::COUNT, || WorkspaceState::Empty);
                workspaces
            }
        };
    }

    if time_machine.tick_time() {
        let time = match stats::time() {
            Ok(t) => t,
            Err(err) => {
                eprintln!("ERROR GETTING TIME: {err}");
                (0, 0)
            }
        };
        let formatted_time = config::format_time(time);
        let time_width = state.text_width(&formatted_time);
        state.time = (formatted_time, config::color_time(time), time_width);
    }

    if time_machine.tick_power() {
        let power = match stats::power() {
            Ok(pow) => pow,
            Err(err) => {
                eprintln!("ERROR GETTING POWER: {err}");
                (0, false)
            },
        };
        let formatted_power = config::format_power(power);
        let power_width = state.text_width(&formatted_power);
        state.power = (formatted_power, config::color_power(power), power_width);
    }

    if time_machine.tick_volume() {
        let volume = match stats::volume() {
            Ok(vol) => vol,
            Err(err) => {
                eprintln!("ERROR GETTING VOLUME: {err}");
                (0, false)
            }
        };
        let formatted_volume = config::format_volume(volume);
        let volume_width = state.text_width(&formatted_volume);
        state.volume = (formatted_volume, config::color_volume(volume), volume_width);
    }
}

fn main() {
    use wayland_client::{
        ClientState, SurfaceConfig, RoleConfig,
        layer_surface::{Interactivity, ExclusiveZone},
    };
    use config::{display, intervals};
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
        width: State::desired_width(&state) as u32, height: State::desired_height() as u32,
        title: String::from(display::TITLE),
        role_config: RoleConfig::LayerSurface {
            anchor: display::ANCHOR,
            layer: display::LAYER,
            margins: display::MARGINS,
            interactivity: Interactivity::None, // I can't see a reason this would ever need to be changed
            exclusive_zone: ExclusiveZone::NoMove, // Or tihs
        },
    };

    // Initialize the client state based on our config, giving it a reference to
    // state so that we can access it later in the render_pixels function.
    let client_state = ClientState::new(&mut state, &config, render_pixels);

    let mut time_machine = TimeMachine::new(intervals::WORKSPACES, intervals::TIME, intervals::VOLUME, intervals::POWER);

    // Create a new signal receiver to process the SIGUSR1 signal
    let mut signals = Signals::new([signal::SIGUSR1, signal::SIGUSR2]).expect("signal creation should succeed");
    let handle = signals.handle();
    // Open a channel to send when the signal is received
    let (tx, rx) = channel();
    thread::spawn(move || {
        for signal in signals.forever() {
            match signal {
                signal::SIGUSR1 => tx.send(UserSignal::SIGUSR1).expect("signal passing should succeed"),
                signal::SIGUSR2 => tx.send(UserSignal::SIGUSR2).expect("signal passing should succeed"),
                _ => unreachable!(),
            }
        }
    });

    while client_state.display_dispatch() {
        match rx.try_recv() {
            Ok(UserSignal::SIGUSR1) => {
                // If SIGUSR1 was received, toggle visibility
                state.shown = !state.shown;
            },
            Ok(UserSignal::SIGUSR2) => {
                // If SIGUSR2 was received, quit gracefully
                break;
            },
            Err(_) => {},
        }

        tick_stats(&mut state, &mut time_machine);

        if let Some(new_widths) = state.new_widths {
            state.time.2 = new_widths.0;
            state.power.2 = new_widths.1;
            state.volume.2 = new_widths.2;

            let desired_width = state.desired_width();

            // We don't need to change the height since it doesn't
            // depend on anything that changes while running it
            client_state.set_size(desired_width as u32, state.display_height as u32);

            state.new_widths = None;
        }
    }

    // This is probably important, the documentation said to do it
    handle.close();
}
