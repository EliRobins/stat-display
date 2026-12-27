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

impl Into<u32> for Anchor {
    fn into(self) -> u32 {
        let mut bitmap = 0;
        if self.top { bitmap |= 0b0001; }
        if self.bottom { bitmap |= 0b0010; }
        if self.left { bitmap |= 0b0100; }
        if self.right { bitmap |= 0b1000; }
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

impl Into<u32> for Layer {
    fn into(self) -> u32 {
        match self {
            Self::Background => 0,
            Self::Bottom => 1,
            Self::Top => 2,
            Self::Overlay => 3,
        }
    }
}

#[allow(unused)]
pub enum Interactivity {
    None,
    Exclusive,
    OnDemand,
}

impl Into<u32> for Interactivity {
    fn into(self) -> u32 {
        match self {
            Self::None => 0,
            Self::Exclusive => 1,
            Self::OnDemand => 2,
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

impl Into<c_wrapper::SurfaceConfig> for SurfaceConfig {
    fn into(self) -> c_wrapper::SurfaceConfig {
        c_wrapper::SurfaceConfig {
            width: self.width as ffi::c_int,
            height: self.height as ffi::c_int,
            title: self.title.as_ptr() as *const i8,
            anchor: self.anchor.into(),
            layer: self.layer.into(),
            margins: self.margins.into(),
            interactivity: self.interactivity.into(),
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

impl Into<c_wrapper::Margins> for Margins {
    fn into(self) -> c_wrapper::Margins {
        c_wrapper::Margins {
            top: self.top as i32,
            right: self.right as i32,
            bottom: self.bottom as i32,
            left: self.left as i32,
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
        let mut pixels = unsafe {
            slice::from_raw_parts_mut(pixels, (width * height) as usize)
        }.chunks_mut(width as usize).map(|row| row as *mut _).collect::<Vec<*mut [u32]>>();
        crate::render_pixels(pixels.as_mut_slice() as *mut _, data as *mut _);
    }
}
