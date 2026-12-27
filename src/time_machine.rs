use timer::Timer;
use std::time::Duration;

#[derive(Debug)]
pub struct TimeMachine {
    workspaces_timer: Timer,
    time_timer: Timer,
    volume_timer: Timer,
    power_timer: Timer,
}

macro_rules! tick {
    ( $self:ident, $timer:ident ) => {
        {
            if $self.$timer.try_get_tick() {
                $self.$timer.send_tick();
                true
            } else {
                false
            }
        }
    }
}

impl TimeMachine {
    /// Initialize a time machine with the correct intervals for each timer
    pub fn new(workspaces_interval: f64, time_interval: f64, volume_interval: f64, power_interval: f64) -> Self {
        Self {
            workspaces_timer: Timer::new(Some(Duration::from_secs_f64(workspaces_interval))),
            time_timer: Timer::new(Some(Duration::from_secs_f64(time_interval))),
            volume_timer: Timer::new(Some(Duration::from_secs_f64(volume_interval))),
            power_timer: Timer::new(Some(Duration::from_secs_f64(power_interval))),
        }
    }

    /// Try to receive a tick from the workspaces timer
    /// If it receives a tick, it sends a tick in response and returns true
    /// Otherwise, it does nothing and returns false
    pub fn tick_workspaces(&mut self) -> bool {
        return tick!(self, workspaces_timer)
    }

    /// Try to receive a tick from the time timer
    /// If it receives a tick, it sends a tick in response and returns true
    /// Otherwise, it does nothing and returns false
    pub fn tick_time(&mut self) -> bool {
        return tick!(self, time_timer);
    }

    /// Try to receive a tick from the volume timer
    /// If it receives a tick, it sends a tick in response and returns true
    /// Otherwise, it does nothing and returns false
    pub fn tick_volume(&mut self) -> bool {
        return tick!(self, volume_timer);
    }

    /// Try to receive a tick from the power timer
    /// If it receives a tick, it sends a tick in response and returns true
    /// Otherwise, it does nothing and returns false
    pub fn tick_power(&mut self) -> bool {
        return tick!(self, power_timer);
    }
}
