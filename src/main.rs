use std::ffi;
unsafe extern "C" {
    fn main_wrapped() -> ffi::c_int;
}

fn main() {
    unsafe { main_wrapped(); }
}
