use timer::Timer;
use std::time::Duration;

#[derive(Debug)]
pub struct TimeMachine {
    workspaces: Timer,
    time: Timer,
    volume: Timer,
    power: Timer,
}

macro_rules! tick {
    ( $self:ident, $timer:ident ) => {
        {
            if $self.$timer.try_recv_tick() {
                $self.$timer.send_tick();
                true
            } else {
                false
            }
        }
    }
}

impl TimeMachine {
    /// Initializes a time machine with the correct intervals for each timer.
    pub fn new(workspaces_interval: f64, time_interval: f64, volume_interval: f64, power_interval: f64) -> Self {
        Self {
            workspaces: Timer::new(Some(Duration::from_secs_f64(workspaces_interval))),
            time: Timer::new(Some(Duration::from_secs_f64(time_interval))),
            volume: Timer::new(Some(Duration::from_secs_f64(volume_interval))),
            power: Timer::new(Some(Duration::from_secs_f64(power_interval))),
        }
    }

    /// Trys to receive a tick from the workspaces timer.
    /// If it receives a tick, it sends a tick in response and returns true.
    /// Otherwise, it does nothing and returns false.
    pub fn tick_workspaces(&mut self) -> bool {
        tick!(self, workspaces)
    }

    /// Trys to receive a tick from the time timer.
    /// If it receives a tick, it sends a tick in response and returns true.
    /// Otherwise, it does nothing and returns false.
    pub fn tick_time(&mut self) -> bool {
        tick!(self, time)
    }

    /// Trys to receive a tick from the volume timer.
    /// If it receives a tick, it sends a tick in response and returns true.
    /// Otherwise, it does nothing and returns false.
    pub fn tick_volume(&mut self) -> bool {
        tick!(self, volume)
    }

    /// Trys to receive a tick from the power timer.
    /// If it receives a tick, it sends a tick in response and returns true.
    /// Otherwise, it does nothing and returns false.
    pub fn tick_power(&mut self) -> bool {
        tick!(self, power)
    }
}
