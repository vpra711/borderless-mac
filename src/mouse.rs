// mouse.rs
// file related to mouse operations

use crate::{
    syscalls::*,
    logger::*,
    SYSTEM_CONFIG
};

pub const MAX_SCREEN_SIZE: i32 = 65535;

pub fn handle_mouse_data(data: MouseData) {
    let screen_size_normalized = SYSTEM_CONFIG.screen_size_normalized;
    let screen_size = SYSTEM_CONFIG.screen_size;
    let mut x = data.x / screen_size_normalized.width;
    let mut y = data.y / screen_size_normalized.height;
    // mac os dock auto visible/hide when hover with mouse requries exact mouse to be positioned at exactly height - 1
    // for width i dont know why i did this.
    if x > screen_size.width {
        x = screen_size.width - 1;
    }
    if y > screen_size.height {
        y = screen_size.height - 1;
    }
    Log::info(format!("x: {}, y: {}, normalized: x: {}, y: {}, wheel_delta: {}", data.x, data.y, x, y, data.wheel_delta).as_str());
    mouse_event(x, y, data.dw_flags as i32, data.wheel_delta);
}

#[derive(Debug, Clone, Copy)]
pub struct MouseData {
    pub x: i32,
    pub y: i32,
    pub wheel_delta: i32,
    pub dw_flags: MouseKey
}

impl MouseData {
	pub fn from(bytes: &[u8; 16]) -> MouseData {
		MouseData {
			x: i32::from_le_bytes(bytes[..4].try_into().unwrap()),
			y: i32::from_le_bytes(bytes[4..8].try_into().unwrap()),
			wheel_delta: i32::from_le_bytes(bytes[8..12].try_into().unwrap()),
			dw_flags: MouseKey::from_le_bytes(bytes[12..16].try_into().unwrap()),
		}
	}

	pub fn as_bytes(&self) -> [u8; 16] {
		let mut bytes = [0u8; 16];
		bytes[..4].copy_from_slice(&self.x.to_le_bytes());
		bytes[4..8].copy_from_slice(&self.y.to_le_bytes());
		bytes[8..12].copy_from_slice(&self.wheel_delta.to_le_bytes());
		bytes[12..16].copy_from_slice(&self.dw_flags.to_le_bytes());
		bytes
	}
}

#[repr(i32)]
#[derive(Copy, Clone, Debug)]
pub enum MouseKey {
    MouseMove = 0x200,
    LButtonDown = 0x201,
    RButtonDown = 0x204,
    MButtonDown = 0x207,
    XButtonDown = 0x20B,
    LButtonUp = 0x202,
    RButtonUp = 0x205,
    MButtonUp = 0x208,
    XButtonUp = 0x20C,
    LButtonDoubleClick = 0x203,
    RButtonDoubleClick = 0x206,
    MButtonDoubleClick = 0x209,
    MouseWheel = 0x20A,
    MouseHWheel = 0x20E,
}

impl From<i32> for MouseKey {
    fn from(value: i32) -> MouseKey {
        match value {
            0x201 => Self::LButtonDown,
            0x204 => Self::RButtonDown,
            0x207 => Self::MButtonDown,
            0x20B => Self::XButtonDown,
            0x202 => Self::LButtonUp,
            0x205 => Self::RButtonUp,
            0x208 => Self::MButtonUp,
            0x20C => Self::XButtonUp,
            0x203 => Self::LButtonDoubleClick,
            0x206 => Self::RButtonDoubleClick,
            0x209 => Self::MButtonDoubleClick,
            0x20A => Self::MouseWheel,
            0x20E => Self::MouseHWheel,
            _ => Self::MouseMove,
        }
    }
}

impl MouseKey {
    pub fn to_le_bytes(self) -> [u8; size_of::<i32>()] {
        (self as i32).to_le_bytes()
    }

    pub fn from_le_bytes(value: [u8; size_of::<i32>()]) -> Self {
        i32::from_le_bytes(value).into()
    }
}
