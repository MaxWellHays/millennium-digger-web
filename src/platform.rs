//! Small web-only extras: gamepad state and vibration (see `web/input.js`).

#[derive(Clone, Copy, Default)]
pub struct Pad {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub fire: bool,
    pub menu: bool,
}

#[cfg(target_arch = "wasm32")]
unsafe extern "C" {
    fn md_gamepad_state() -> i32;
    fn md_vibrate(ms: i32);
}

pub fn gamepad() -> Pad {
    #[cfg(target_arch = "wasm32")]
    let b = unsafe { md_gamepad_state() };
    #[cfg(not(target_arch = "wasm32"))]
    let b = 0;
    Pad { left: b & 1 != 0, right: b & 2 != 0, up: b & 4 != 0, down: b & 8 != 0, fire: b & 16 != 0, menu: b & 32 != 0 }
}

pub fn vibrate(ms: i32) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        md_vibrate(ms)
    };
    #[cfg(not(target_arch = "wasm32"))]
    let _ = ms;
}
