#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::cast_sign_loss)]
#![allow(clippy::cast_possible_wrap)]

mod config;
mod stats;
mod time_machine;
mod state;
mod misc_types;
mod drawing;

use state::State;
use misc_types::{Rectangle, WorkspaceState};
use time_machine::TimeMachine;
use wayland_client::Pixels;

fn render_pixels(pixels: &mut Pixels, state: &mut State) {
    use config::colors;

    state.display_width = pixels.width();
    state.display_height = pixels.height();

    if state.shown {
        drawing::draw_display(state, pixels);
    } else {
        let display = Rectangle {
            top_left: (0, 0),
            bottom_right: (state.display_width, state.display_height),
        };

        drawing::draw_rect(pixels, &display, colors::TRANSPARENT);
    }
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
enum UserSignal {
    SIGUSR1,
    SIGUSR2,
}

fn tick_stats(state: &mut State, time_machine: &mut TimeMachine) -> (bool, bool, bool, bool) {
    let mut changed_stats = (false, false, false, false);

    if time_machine.tick_workspaces() {
        changed_stats.0 = state.set_workspaces();
    }

    if time_machine.tick_time() {
        changed_stats.1 = state.set_time();
    }

    if time_machine.tick_power() {
        changed_stats.2 = state.set_power();
    }

    if time_machine.tick_volume() {
        changed_stats.3 = state.set_volume();
    }

    changed_stats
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
    let mut client_state = ClientState::new(&mut state, &config, render_pixels);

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
        if client_state.should_close() {
            break;
        }

        match rx.try_recv() {
            Ok(UserSignal::SIGUSR1) => {
                client_state.set_changed();
                // If SIGUSR1 was received, toggle visibility
                state.shown = !state.shown;
            },
            Ok(UserSignal::SIGUSR2) => {
                // If SIGUSR2 was received, quit gracefully
                break;
            },
            Err(_) => {},
        }

        let changed_stats = tick_stats(&mut state, &mut time_machine);

        if changed_stats.0 || changed_stats.1 || changed_stats.2 || changed_stats.3 {
            client_state.set_changed();

            let desired_width = state.desired_width();

            // We don't need to change the height since it doesn't
            // depend on anything that changes while running it
            client_state.set_size(desired_width as u32, state.display_height as u32);
        }
    }

    // This is probably important, the documentation said to do it
    handle.close();
}
