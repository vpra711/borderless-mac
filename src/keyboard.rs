// keyboard related actions

use crate::{
    syscalls::keyboard_event,
	logger::*,
};

const LLKHP_UP: i32 = 0x80;

pub fn handle_keyboard_data(data: KeyboardData) {
    let is_key_down = (data.dw_flags & LLKHP_UP) == 0;
	let Ok(vk) = VirtualKey::try_from(data.vk) else {
	    Log::error(format!("keyboard: received unknown windows key: {}", data.vk).as_str());
        return
	};
    Log::info(format!("key: {:?}, pressed: {}", vk, is_key_down).as_str());
    keyboard_event(data.vk, data.dw_flags)
}

#[derive(Debug, Clone, Copy)]
pub struct KeyboardData {
	pub vk: i32,
	pub dw_flags: i32
}

impl KeyboardData {
	pub fn from(bytes: &[u8; 16]) -> KeyboardData {
		KeyboardData {
			vk: i32::from_le_bytes(bytes[8..12].try_into().unwrap()),
			dw_flags: i32::from_le_bytes(bytes[12..].try_into().unwrap())
		}
	}

	pub fn as_bytes(&self) -> [u8; 16] {
		let mut bytes = [0u8; 16];
		bytes[8..12].copy_from_slice(&self.vk.to_le_bytes());
		bytes[12..].copy_from_slice(&self.dw_flags.to_le_bytes());
		bytes
	}
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VirtualKey {
    // Modifiers
    Capital  = 0x14,
    NumLock  = 0x90,
    Scroll   = 0x91,
    Shift    = 0x10,
    Control  = 0x11,
    Menu     = 0x12,
    LShift   = 0xA0,
    RShift   = 0xA1,
    LControl = 0xA2,
    RControl = 0xA3,
    LMenu    = 0xA4,
    RMenu    = 0xA5,
    LWin     = 0x5B,
    RWin     = 0x5C,
    Apps     = 0x5D,

    // Navigation & Editing
    Back   = 0x08,
    Tab    = 0x09,
    Clear  = 0x0C,
    Return = 0x0D,
    Pause  = 0x13,
    Escape = 0x1B,
    Space  = 0x20,
    Prior  = 0x21,
    Next   = 0x22,
    End    = 0x23,
    Home   = 0x24,
    Left   = 0x25,
    Up     = 0x26,
    Right  = 0x27,
    Down   = 0x28,
    Insert = 0x2D,
    Delete = 0x2E,
    Help   = 0x2F,

    // Letters
    A = 0x41, B = 0x42, C = 0x43, D = 0x44, E = 0x45,
    F = 0x46, G = 0x47, H = 0x48, I = 0x49, J = 0x4A,
    K = 0x4B, L = 0x4C, M = 0x4D, N = 0x4E, O = 0x4F,
    P = 0x50, Q = 0x51, R = 0x52, S = 0x53, T = 0x54,
    U = 0x55, V = 0x56, W = 0x57, X = 0x58, Y = 0x59,
    Z = 0x5A,

    // Digits
    D0 = 0x30, D1 = 0x31, D2 = 0x32, D3 = 0x33, D4 = 0x34,
    D5 = 0x35, D6 = 0x36, D7 = 0x37, D8 = 0x38, D9 = 0x39,

    // OEM / Punctuation (US ANSI)
    Oem1      = 0xBA, // ;:
    OemPlus   = 0xBB, // =+
    OemComma  = 0xBC, // ,<
    OemMinus  = 0xBD, // -_
    OemPeriod = 0xBE, // .>
    Oem2      = 0xBF, // /?
    Oem3      = 0xC0, // `~
    Oem4      = 0xDB, // [{
    Oem5      = 0xDC, // \|
    Oem6      = 0xDD, // ]}
    Oem7      = 0xDE, // '"
    Oem102    = 0xE2, // ISO extra key

    // Numpad
    Numpad0   = 0x60,
    Numpad1   = 0x61,
    Numpad2   = 0x62,
    Numpad3   = 0x63,
    Numpad4   = 0x64,
    Numpad5   = 0x65,
    Numpad6   = 0x66,
    Numpad7   = 0x67,
    Numpad8   = 0x68,
    Numpad9   = 0x69,
    Multiply  = 0x6A,
    Add       = 0x6B,
    Separator = 0x6C,
    Subtract  = 0x6D,
    Decimal   = 0x6E,
    Divide    = 0x6F,

    // Function
    F1  = 0x70, F2  = 0x71, F3  = 0x72, F4  = 0x73,
    F5  = 0x74, F6  = 0x75, F7  = 0x76, F8  = 0x77,
    F9  = 0x78, F10 = 0x79, F11 = 0x7A, F12 = 0x7B,
    F13 = 0x7C, F14 = 0x7D, F15 = 0x7E, F16 = 0x7F,
    F17 = 0x80, F18 = 0x81, F19 = 0x82, F20 = 0x83,
    F21 = 0x84, F22 = 0x85, F23 = 0x86, F24 = 0x87,

    // Volume & Media
    VolumeMute     = 0xAD,
    VolumeDown     = 0xAE,
    VolumeUp       = 0xAF,
    MediaNextTrack = 0xB0,
    MediaPrevTrack = 0xB1,
    MediaStop      = 0xB2,
    MediaPlayPause = 0xB3,

    // Misc
    Select   = 0x29,
    Print    = 0x2A,
    Execute  = 0x2B,
    Snapshot = 0x2C,
}

impl TryFrom<i32> for VirtualKey {
    type Error = i32;
    fn try_from(key: i32) -> Result<Self, Self::Error> {
		let key = match key {
			// Modifiers
            0x14 => Self::Capital,
            0x90 => Self::NumLock,
            0x91 => Self::Scroll,
            0x10 => Self::Shift,
            0x11 => Self::Control,
            0x12 => Self::Menu,
            0xA0 => Self::LShift,
            0xA1 => Self::RShift,
            0xA2 => Self::LControl,
            0xA3 => Self::RControl,
            0xA4 => Self::LMenu,
            0xA5 => Self::RMenu,
            0x5B => Self::LWin,
            0x5C => Self::RWin,
            0x5D => Self::Apps,

            // Navigation & Editing
            0x08 => Self::Back,
            0x09 => Self::Tab,
            0x0C => Self::Clear,
            0x0D => Self::Return,
            0x13 => Self::Pause,
            0x1B => Self::Escape,
            0x20 => Self::Space,
            0x21 => Self::Prior,
            0x22 => Self::Next,
            0x23 => Self::End,
            0x24 => Self::Home,
            0x25 => Self::Left,
            0x26 => Self::Up,
            0x27 => Self::Right,
            0x28 => Self::Down,
            0x2D => Self::Insert,
            0x2E => Self::Delete,
            0x2F => Self::Help,

            // Letters
            0x41 => Self::A, 0x42 => Self::B, 0x43 => Self::C, 0x44 => Self::D, 0x45 => Self::E,
            0x46 => Self::F, 0x47 => Self::G, 0x48 => Self::H, 0x49 => Self::I, 0x4A => Self::J,
            0x4B => Self::K, 0x4C => Self::L, 0x4D => Self::M, 0x4E => Self::N, 0x4F => Self::O,
            0x50 => Self::P, 0x51 => Self::Q, 0x52 => Self::R, 0x53 => Self::S, 0x54 => Self::T,
            0x55 => Self::U, 0x56 => Self::V, 0x57 => Self::W, 0x58 => Self::X, 0x59 => Self::Y,
            0x5A => Self::Z,

            // Digits
            0x30 => Self::D0, 0x31 => Self::D1, 0x32 => Self::D2, 0x33 => Self::D3, 0x34 => Self::D4,
            0x35 => Self::D5, 0x36 => Self::D6, 0x37 => Self::D7, 0x38 => Self::D8, 0x39 => Self::D9,

            // OEM / Punctuation
            0xBA => Self::Oem1,
            0xBB => Self::OemPlus,
            0xBC => Self::OemComma,
            0xBD => Self::OemMinus,
            0xBE => Self::OemPeriod,
            0xBF => Self::Oem2,
            0xC0 => Self::Oem3,
            0xDB => Self::Oem4,
            0xDC => Self::Oem5,
            0xDD => Self::Oem6,
            0xDE => Self::Oem7,
            0xE2 => Self::Oem102,

            // Numpad
            0x60 => Self::Numpad0, 0x61 => Self::Numpad1, 0x62 => Self::Numpad2, 0x63 => Self::Numpad3,
            0x64 => Self::Numpad4, 0x65 => Self::Numpad5, 0x66 => Self::Numpad6, 0x67 => Self::Numpad7,
            0x68 => Self::Numpad8, 0x69 => Self::Numpad9,
            0x6A => Self::Multiply,
            0x6B => Self::Add,
            0x6C => Self::Separator,
            0x6D => Self::Subtract,
            0x6E => Self::Decimal,
            0x6F => Self::Divide,

            // Function
            0x70 => Self::F1,  0x71 => Self::F2,  0x72 => Self::F3,  0x73 => Self::F4,
            0x74 => Self::F5,  0x75 => Self::F6,  0x76 => Self::F7,  0x77 => Self::F8,
            0x78 => Self::F9,  0x79 => Self::F10, 0x7A => Self::F11, 0x7B => Self::F12,
            0x7C => Self::F13, 0x7D => Self::F14, 0x7E => Self::F15, 0x7F => Self::F16,
            0x80 => Self::F17, 0x81 => Self::F18, 0x82 => Self::F19, 0x83 => Self::F20,
            0x84 => Self::F21, 0x85 => Self::F22, 0x86 => Self::F23, 0x87 => Self::F24,

            // Volume & Media
            0xAD => Self::VolumeMute,
            0xAE => Self::VolumeDown,
            0xAF => Self::VolumeUp,
            0xB0 => Self::MediaNextTrack,
            0xB1 => Self::MediaPrevTrack,
            0xB2 => Self::MediaStop,
            0xB3 => Self::MediaPlayPause,

            // Misc
            0x29 => Self::Select,
            0x2A => Self::Print,
            0x2B => Self::Execute,
            0x2C => Self::Snapshot,

            _ => return Err(key),
		};
		Ok(key)
    }
}
