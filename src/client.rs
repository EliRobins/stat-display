use std::{
    time::Duration,
    ffi,
};

pub struct Anchor  {
    pub top: bool,
    pub bottom: bool,
    pub left: bool,
    pub right: bool,
}

impl From<Anchor> for u32 {
    fn from(anchor: Anchor) -> u32 {
        let mut bitmap = 0;
        if anchor.top { bitmap |= 0b0001; }
        if anchor.bottom { bitmap |= 0b0010; }
        if anchor.left { bitmap |= 0b0100; }
        if anchor.right { bitmap |= 0b1000; }
        bitmap
    }
}

#[allow(unused)]
pub enum Layer {
    Background,
    Bottom,
    Top,
    Overlay,
}

impl From<Layer> for u32 {
    fn from(layer: Layer) -> u32 {
        match layer {
            Layer::Background => 0,
            Layer::Bottom => 1,
            Layer::Top => 2,
            Layer::Overlay => 3,
        }
    }
}

#[allow(unused)]
pub enum Interactivity {
    None,
    Exclusive,
    OnDemand,
}

impl From<Interactivity> for u32 {
    fn from(interactivity: Interactivity) -> u32 {
        match interactivity {
            Interactivity::None => 0,
            Interactivity::Exclusive => 1,
            Interactivity::OnDemand => 2,
        }
    }
}

pub struct SurfaceConfig {
    pub width: u32,
    pub height: u32,
    pub title: String,
    pub anchor: Anchor,
    pub layer: Layer,
    pub margins: Margins,
    pub interactivity: Interactivity,
}

impl From<SurfaceConfig> for c_wrapper::SurfaceConfig {
    fn from(config: SurfaceConfig) -> c_wrapper::SurfaceConfig {
        c_wrapper::SurfaceConfig {
            width: config.width as ffi::c_int,
            height: config.height as ffi::c_int,
            title: config.title.as_ptr() as *const i8,
            anchor: config.anchor.into(),
            layer: config.layer.into(),
            margins: config.margins.into(),
            interactivity: config.interactivity.into(),
        }
    }
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
pub struct Margins {
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
    pub left: u32,
}

impl From<Margins> for c_wrapper::Margins {
    fn from(margins: Margins) -> c_wrapper::Margins {
        c_wrapper::Margins {
            top: margins.top as i32,
            right: margins.right as i32,
            bottom: margins.bottom as i32,
            left: margins.left as i32,
        }
    }
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
pub struct ClientState(c_wrapper::Opaque);

#[allow(dead_code)]
impl ClientState {
    /// Initialize the client state based on a config and a pointer to user data
    pub fn init<T>(config: SurfaceConfig, user_data: &mut T) -> Self {
       let client_state = unsafe {
           c_wrapper::init(&config.into() as *const c_wrapper::SurfaceConfig, user_data as *mut T as *mut ffi::c_void)
       };
       Self(client_state)
    }

    /// A blocking check that determines if/when the next frame should occur
    pub fn display_dispatch(&self) -> bool {
        let dispatch = unsafe {
            c_wrapper::display_dispatch(self.0)
        };
        dispatch != 0
    }

    /// Outputs whether or not the display should close
    pub fn should_close(&self) -> bool {
        unsafe {
            c_wrapper::should_close(self.0)
        }
    }

    /// Sets the size of the display
    pub fn set_size(&self, width: u32, height: u32) {
        unsafe {
            c_wrapper::set_size(self.0, width, height);
        }
    }

    /// Gets the time of the last frame
    pub fn get_last_frame_time(&self) -> u32 {
        unsafe {
            c_wrapper::get_last_frame_time(self.0)
        }
    }

    /// Gets the duration of the last frame
    pub fn get_dt(&self) -> Duration {
        let frame_time = unsafe {
            c_wrapper::get_dt(self.0)
        };
        Duration::from_millis(u64::from(frame_time))
    }

    /// Gets the stored width of the display
    pub fn get_width(&self) -> u32 {
        let width = unsafe {
            c_wrapper::get_width(self.0)
        };
        width as u32
    }

    /// Gets the stored height of the display
    pub fn get_height(&self) -> u32{
        let height = unsafe {
            c_wrapper::get_height(self.0)
        };
        height as u32
    }
}

mod c_wrapper {
    use std::{ffi, slice};

    #[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
    #[repr(C)]
    pub struct Margins {
        pub top: ffi::c_int,
        pub right: ffi::c_int,
        pub bottom: ffi::c_int,
        pub left: ffi::c_int,
    }

    #[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
    #[repr(C)]
    pub struct SurfaceConfig {
        pub width: ffi::c_int,
        pub height: ffi::c_int,
        pub title: *const ffi::c_char,
        pub anchor: u32,
        pub layer: u32,
        pub margins: Margins,
        pub interactivity: u32,
    }

    #[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
    #[repr(transparent)]
    pub struct Opaque {
        ptr: *mut ffi::c_void,
    }

    unsafe extern "C" {
        pub fn init(config: *const SurfaceConfig, user_data: *mut ffi::c_void) -> Opaque;
        pub fn display_dispatch(client_state: Opaque) -> ffi::c_int;
        pub fn should_close(client_state: Opaque) -> bool;
        pub fn set_size(client_state: Opaque, width: u32, height: u32);
        pub fn get_last_frame_time(client_state: Opaque) -> u32;
        pub fn get_dt(client_state: Opaque) -> u32;
        pub fn get_width(client_state: Opaque) -> ffi::c_int;
        pub fn get_height(client_state: Opaque) -> ffi::c_int;
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn render_pixels(pixels: *mut u32, width: ffi::c_int, height: ffi::c_int, data: *mut ffi::c_void) {
        use crate::state::State;
        use crate::misc_types::Pixels;

        let pixels_slice = unsafe {
            slice::from_raw_parts_mut(pixels, (width * height) as usize)
        };

        let mut pixels = Pixels::new(pixels_slice, width as usize, height as usize);

        crate::render_pixels(&mut pixels, unsafe {
            (data as *mut State).as_mut().expect("state pointer should be valid")
        });
    }
}
