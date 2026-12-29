use std::{
    time::Duration,
    ffi, marker,
};

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
pub enum Anchor  {
    #[default]
    None,
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl From<Anchor> for u32 {
    fn from(anchor: Anchor) -> Self {
        match anchor {
            Anchor::Top         => 0b0001,
            Anchor::Bottom      => 0b0010,
            Anchor::Left        => 0b0100,
            Anchor::Right       => 0b1000,
            Anchor::TopLeft     => 0b0101,
            Anchor::TopRight    => 0b1001,
            Anchor::BottomLeft  => 0b0110,
            Anchor::BottomRight => 0b1010,
            Anchor::None        => 0b0000,
        }
    }
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
pub enum Layer {
    Background,
    Bottom,
    Top,
    Overlay,
}

impl From<Layer> for u32 {
    fn from(layer: Layer) -> Self {
        match layer {
            Layer::Background => 0,
            Layer::Bottom     => 1,
            Layer::Top        => 2,
            Layer::Overlay    => 3,
        }
    }
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
pub enum Interactivity {
    #[default]
    None,
    Exclusive,
    OnDemand,
}

impl From<Interactivity> for u32 {
    fn from(interactivity: Interactivity) -> Self {
        match interactivity {
            Interactivity::None      => 0,
            Interactivity::Exclusive => 1,
            Interactivity::OnDemand  => 2,
        }
    }
}

#[derive(Clone, Hash, PartialEq, Eq, Debug)]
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
    fn from(config: SurfaceConfig) -> Self {
        Self {
            width: config.width as ffi::c_int,
            height: config.height as ffi::c_int,
            title: config.title.as_ptr().cast::<ffi::c_char>(),
            anchor: config.anchor.into(),
            layer: config.layer.into(),
            margins: config.margins.into(),
            interactivity: config.interactivity.into(),
        }
    }
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
pub struct Margins {
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
    pub left: u32,
}

impl From<Margins> for c_wrapper::Margins {
    fn from(margins: Margins) -> Self {
        Self {
            top: margins.top as i32,
            right: margins.right as i32,
            bottom: margins.bottom as i32,
            left: margins.left as i32,
        }
    }
}

#[derive(Hash, PartialEq, Eq, Debug)]
pub struct Pixels<'a> {
    buffer: &'a mut [u32],
    width: usize,
    height: usize,
}

impl<'a> Pixels<'a> {
    pub const fn new(buffer: &'a mut [u32], width: usize, height: usize) -> Self {
        Self {
            buffer,
            width,
            height,
        }
    }
    
    pub const fn set(&mut self, x: usize, y: usize, Color(value): Color) {
        if x < self.width && y < self.height {
            self.buffer[y * self.width + x] = value;
        }
    }

    pub const fn width(&self) -> usize {
        self.width
    }

    pub const fn height(&self) -> usize {
        self.height
    }
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
pub struct Color(u32);

const fn lerp(x: u8, y: u8, t: f32) -> u8 {
    (x as f32 * (1.0 - t) + y as f32 * t) as u8
}

impl Color {
    pub const fn new(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        let alpha_component = (alpha as u32) << 24;
        let red_component = (red as u32) << 16;
        let green_component = (green as u32) << 8;
        let blue_component = blue as u32;
        Self(alpha_component + red_component + green_component + blue_component)
    }

    pub const fn red(self) -> u8 {
        (self.0 >> 16) as u8
    }

    pub const fn green(self) -> u8 {
        (self.0 >> 8) as u8
    }

    pub const fn blue(self) -> u8 {
        self.0 as u8
    }

    pub const fn alpha(self) -> u8 {
        (self.0 >> 24) as u8
    }

    pub const fn lerp_components(x: Self, y: Self, (t_red, t_green, t_blue, t_alpha): (f32, f32, f32, f32)) -> Self {
        let lerped_red = lerp(x.red(), y.red(), t_red);
        let lerped_green = lerp(x.green(), y.green(), t_green);
        let lerped_blue = lerp(x.blue(), y.blue(), t_blue);
        let lerped_alpha = lerp(x.alpha(), y.alpha(), t_alpha);

        Self::new(lerped_red, lerped_green, lerped_blue, lerped_alpha)
    }

    pub const fn lerp(x: Self, y: Self, t: f32) -> Self {
        Self::lerp_components(x, y, (t, t, t, t))
    }
}

pub struct ClientState<T> {
    ptr: c_wrapper::OpaqueMut,
    pixel_renderer: Box<c_wrapper::PixelRendererBox>,
    _marker: marker::PhantomData<T>
}

fn construct_pixel_renderer_box<T: 'static>(render_pixels: impl Fn(&mut Pixels, &mut T) + 'static) -> c_wrapper::PixelRendererBox {
    use std::slice;

    let pixel_renderer_box = move |pixels: *mut u32, width: ffi::c_int, height: ffi::c_int, data: *mut ffi::c_void| {
        let pixels_slice = unsafe {
            slice::from_raw_parts_mut(pixels, (width * height) as usize)
        };

        let mut pixels = Pixels::new(pixels_slice, width as usize, height as usize);

        let data_reference = unsafe {
            data.cast::<T>().as_mut().expect("data pointer should be valid")
        };

        render_pixels(&mut pixels, data_reference);
    };

    Box::new(pixel_renderer_box)
}

#[allow(dead_code)]
impl<T: 'static> ClientState<T> {
    /// Initialize the client state based on a config and a pointer to user data
    pub fn new(user_data: &mut T, config: SurfaceConfig, render_pixels: impl Fn(&mut Pixels, &mut T) + 'static) -> Self {
        use std::ptr;

        let c_config = &config.into() as *const c_wrapper::SurfaceConfig;
        let c_user_data = ptr::from_mut(user_data).cast::<ffi::c_void>();

        let pixel_renderer = Box::new(construct_pixel_renderer_box(render_pixels));
        let raw_pixel_renderer = Box::into_raw(pixel_renderer);
        let c_pixel_renderer = raw_pixel_renderer as *const ffi::c_void;

        let client_state = unsafe {
            c_wrapper::init_client(c_config, c_user_data, c_pixel_renderer)
        };

        Self {
            ptr: client_state,
            pixel_renderer: unsafe { Box::from_raw(raw_pixel_renderer) },
            _marker: marker::PhantomData,
        }
    }

    /// A blocking check that determines if/when the next frame should occur.
    pub fn display_dispatch(&self) -> bool {
        let dispatch = unsafe {
            c_wrapper::display_dispatch(self.ptr)
        };
        dispatch != 0
    }

    /// Whether or not the display should close.
    /// # Returns
    ///
    /// `bool` - If the display should close.
    pub fn should_close(&self) -> bool {
        unsafe {
            c_wrapper::should_close(self.ptr.as_const())
        }
    }

    /// Requests to set the size of the display.
    /// # Arguments
    ///
    /// `width` - How wide in pixels the display should request to be set to.
    /// `height` - How high in pixels the display should request to be set to.
    pub fn set_size(&self, width: u32, height: u32) {
        unsafe {
            c_wrapper::set_size(self.ptr, width, height);
        }
    }

    /// Gets the time of the last frame.
    /// # Returns
    ///
    /// `u32` - The time at which the last frame occured.
    pub fn last_frame_time(&self) -> u32 {
        unsafe {
            c_wrapper::get_last_frame_time(self.ptr.as_const())
        }
    }

    /// Gets the duration of the last frame.
    /// # Returns
    ///
    /// `Duration` - A duration representing how long the last frame took.
    pub fn dt(&self) -> Duration {
        let frame_time = unsafe {
            c_wrapper::get_dt(self.ptr.as_const())
        };
        Duration::from_millis(u64::from(frame_time))
    }

    /// Gets the width of the display.
    /// # Returns
    ///
    /// `u32` - The width in pixels of the display
    pub fn width(&self) -> u32 {
        let width = unsafe {
            c_wrapper::get_width(self.ptr.as_const())
        };
        width as u32
    }

    /// Gets the height of the display.
    /// # Returns
    ///
    /// `u32` - The height in pixels of the display
    pub fn height(&self) -> u32 {
        let height = unsafe {
            c_wrapper::get_height(self.ptr.as_const())
        };
        height as u32
    }
}

impl<T> Drop for ClientState<T> {
    fn drop(&mut self) {
        unsafe {
            // Destroys the client, setting it completely empty and destroying the necessary components
            c_wrapper::destroy(self.ptr);
        }

        // Make sure the pixel renderer is dropped
        let _ = self.pixel_renderer;
    }
}

mod c_wrapper {
    use std::ffi;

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
    pub struct OpaqueConst {
        ptr: *const ffi::c_void,
    }

    #[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
    #[repr(transparent)]
    pub struct OpaqueMut {
        ptr: *mut ffi::c_void,
    }

    impl OpaqueMut {
        pub fn as_const(self) -> OpaqueConst {
            self.into()
        }
    }

    impl From<OpaqueMut> for OpaqueConst {
        fn from(opaque_const: OpaqueMut) -> Self {
            Self {
                ptr: opaque_const.ptr.cast_const(),
            }
        }
    }

    unsafe extern "C" {
        pub fn init_client(config: *const SurfaceConfig, user_data: *mut ffi::c_void, pixel_renderer: *const ffi::c_void) -> OpaqueMut;
        pub fn display_dispatch(client_state: OpaqueMut) -> ffi::c_int;
        pub fn should_close(client_state: OpaqueConst) -> bool;
        pub fn set_size(client_state: OpaqueMut, width: u32, height: u32);
        pub fn get_last_frame_time(client_state: OpaqueConst) -> u32;
        pub fn get_dt(client_state: OpaqueConst) -> u32;
        pub fn get_width(client_state: OpaqueConst) -> ffi::c_int;
        pub fn get_height(client_state: OpaqueConst) -> ffi::c_int;
        pub fn destroy(client_state: OpaqueMut);
    }

    pub type PixelRendererBox = Box<dyn Fn(*mut u32, ffi::c_int, ffi::c_int, *mut ffi::c_void)+ 'static>;

    #[unsafe(no_mangle)]
    pub extern "C" fn render_pixels(pixels: *mut u32, width: ffi::c_int, height: ffi::c_int, data: *mut ffi::c_void, c_pixel_renderer: *const ffi::c_void) {
        let pixel_renderer = unsafe {
            // Get the boxed pixel renderer back from the C void pointer
            // Casting to a mut pointer here is fine since we'll put it back afterwards
            Box::from_raw(c_pixel_renderer.cast_mut().cast::<PixelRendererBox>())
        };

        // Call the pixel renderer on the data passed in
        pixel_renderer(pixels, width, height, data);

        // Ensure that the pixel renderer doesn't get dropped at the end of this scope
        let _ = Box::into_raw(pixel_renderer);
    }
}
