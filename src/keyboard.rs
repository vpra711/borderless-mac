// keyboard related actions

use crate::{
    syscalls::keyboard_event,
	logger::*,
};

const LLKHP_UP: i32 = 0x80;

pub fn handle_keyboard_data(data: KeyboardData) {
    let is_key_down = (data.dw_flags & LLKHP_UP) == 0;
    Log::info(format!("key: {:?}, pressed: {}", data.vk, is_key_down).as_str());
    keyboard_event(data.vk as i32, is_key_down)
}

#[derive(Debug, Clone, Copy)]
pub struct KeyboardData {
	pub vk: VirtualKey,
	pub dw_flags: i32
}

impl KeyboardData {
	pub fn from(bytes: &[u8; 16]) -> KeyboardData {
		KeyboardData {
			vk: VirtualKey::from_le_bytes(bytes[8..12].try_into().unwrap()),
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
    Capital   = 0x14,
    NumLock   = 0x90,
    Shift     = 0x10,
    Control   = 0x11,
    Menu      = 0x12,
    LShift    = 0xA0,
    RShift    = 0xA1,
    LControl  = 0xA2,
    RControl  = 0xA3,
    LMenu     = 0xA4,
    RMenu     = 0xA5,
    LWin      = 0x5B,
    RWin      = 0x5C,

    // Navigation & Editing
    Escape    = 0x1B,
    Back      = 0x08,
    Tab       = 0x09,
    Return    = 0x0D,
    Space     = 0x20,
    Prior     = 0x21,
    Next      = 0x22,
    End       = 0x23,
    Home      = 0x24,
    Left      = 0x25,
    Up        = 0x26,
    Right     = 0x27,
    Down      = 0x28,
    Insert    = 0x2D,
    Delete    = 0x2E,
    Help      = 0x2F,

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

    // OEM / Punctuation
    Oem1     = 0xBA,
    OemPlus  = 0xBB,
    OemComma = 0xBC,
    OemMinus = 0xBD,
    OemPeriod= 0xBE,
    Oem2     = 0xBF,
    Oem3     = 0xC0,

    // Numpad
    Numpad0    = 0x60,
    Numpad1    = 0x61,
    Numpad2    = 0x62,
    Numpad3    = 0x63,
    Numpad4    = 0x64,
    Numpad5    = 0x65,
    Numpad6    = 0x66,
    Numpad7    = 0x67,
    Numpad8    = 0x68,
    Numpad9    = 0x69,
    Multiply   = 0x6A,
    Add        = 0x6B,
    Separator  = 0x6C,
    Subtract   = 0x6D,
    Decimal    = 0x6E,
    Divide     = 0x6F,

    // Function
    F1  = 0x70, F2  = 0x71, F3  = 0x72, F4  = 0x73,
    F5  = 0x74, F6  = 0x75, F7  = 0x76, F8  = 0x77,
    F9  = 0x78, F10 = 0x79, F11 = 0x7A, F12 = 0x7B,

    // Media
    MediaNextTrack   = 0xB0,
    MediaPrevTrack   = 0xB1,
    MediaStop        = 0xB2,
    MediaPlayPause   = 0xB3,

    // Misc
    Print    = 0x2A,
    Execute  = 0x2B,
    Snapshot = 0x2C,
    Select   = 0x29,
}

impl VirtualKey {
    pub fn from_le_bytes(value: [u8; size_of::<VirtualKey>()]) -> Self {
        let key = u32::from_le_bytes(value);
        match key {
			0x14 => VirtualKey::Capital,
			0x90 => VirtualKey::NumLock,
			0x10 => VirtualKey::Shift,
			0x11 => VirtualKey::Control,
			0x12 => VirtualKey::Menu,
			0x08 => VirtualKey::Back,
			0x09 => VirtualKey::Tab,
			0x0D => VirtualKey::Return,
			0x20 => VirtualKey::Space,
			0x21 => VirtualKey::Prior,
			0x22 => VirtualKey::Next,
			0x23 => VirtualKey::End,
			0x24 => VirtualKey::Home,

			0x25 => VirtualKey::Left, 0x26 => VirtualKey::Up, 0x27 => VirtualKey::Right, 0x28 => VirtualKey::Down,

			0x29 => VirtualKey::Select,
			0x2A => VirtualKey::Print,
			0x2B => VirtualKey::Execute,
			0x2C => VirtualKey::Snapshot,
			0x2D => VirtualKey::Insert,
			0x2E => VirtualKey::Delete,
			0x2F => VirtualKey::Help,

			0x60 => VirtualKey::Numpad0, 0x61 => VirtualKey::Numpad1, 0x62 => VirtualKey::Numpad2, 0x63 => VirtualKey::Numpad3, 0x64 => VirtualKey::Numpad4,
			0x65 => VirtualKey::Numpad5, 0x66 => VirtualKey::Numpad6, 0x67 => VirtualKey::Numpad7, 0x68 => VirtualKey::Numpad8, 0x69 => VirtualKey::Numpad9,

			0x6A => VirtualKey::Multiply,
			0x6B => VirtualKey::Add,
			0x6C => VirtualKey::Separator,
			0x6D => VirtualKey::Subtract,
			0x6E => VirtualKey::Decimal,
			0x6F => VirtualKey::Divide,

			0xBA => VirtualKey::Oem1,
			0xBB => VirtualKey::OemPlus,
			0xBC => VirtualKey::OemComma,
			0xBD => VirtualKey::OemMinus,
			0xBE => VirtualKey::OemPeriod,
			0xBF => VirtualKey::Oem2,
			0xC0 => VirtualKey::Oem3,
			0xB0 => VirtualKey::MediaNextTrack,
			0xB1 => VirtualKey::MediaPrevTrack,
			0xB2 => VirtualKey::MediaStop,
			0xB3 => VirtualKey::MediaPlayPause,

			0x5B => VirtualKey::LWin, 0x5C => VirtualKey::RWin,
			0xA0 => VirtualKey::LShift, 0xA1 => VirtualKey::RShift,
			0xA2 => VirtualKey::LControl, 0xA3 => VirtualKey::RControl,
			0xA4 => VirtualKey::LMenu, 0xA5 => VirtualKey::RMenu,

			0x70 => VirtualKey::F1, 0x71 => VirtualKey::F2, 0x72 => VirtualKey::F3, 0x73 => VirtualKey::F4, 0x74 => VirtualKey::F5,
			0x75 => VirtualKey::F6, 0x76 => VirtualKey::F7, 0x77 => VirtualKey::F8, 0x78 => VirtualKey::F9, 0x79 => VirtualKey::F10,
			0x7A => VirtualKey::F11, 0x7B => VirtualKey::F12,

		    0x41 => VirtualKey::A, 0x42 => VirtualKey::B, 0x43 => VirtualKey::C, 0x44 => VirtualKey::D, 0x45 => VirtualKey::E,
		    0x46 => VirtualKey::F, 0x47 => VirtualKey::G, 0x48 => VirtualKey::H, 0x49 => VirtualKey::I, 0x4A => VirtualKey::J,
		    0x4B => VirtualKey::K, 0x4C => VirtualKey::L, 0x4D => VirtualKey::M, 0x4E => VirtualKey::N, 0x4F => VirtualKey::O,
		    0x50 => VirtualKey::P, 0x51 => VirtualKey::Q, 0x52 => VirtualKey::R, 0x53 => VirtualKey::S, 0x54 => VirtualKey::T,
		    0x55 => VirtualKey::U, 0x56 => VirtualKey::V, 0x57 => VirtualKey::W, 0x58 => VirtualKey::X, 0x59 => VirtualKey::Y,
		    0x5A => VirtualKey::Z,

		    0x30 => VirtualKey::D0, 0x31 => VirtualKey::D1, 0x32 => VirtualKey::D2, 0x33 => VirtualKey::D3, 0x34 => VirtualKey::D4,
		    0x35 => VirtualKey::D5, 0x36 => VirtualKey::D6, 0x37 => VirtualKey::D7, 0x38 => VirtualKey::D8, 0x39 => VirtualKey::D9,

			_ => VirtualKey::Escape,
		}
	}

	pub fn to_le_bytes(self) -> [u8; size_of::<VirtualKey>()] {
        (self as u32).to_le_bytes()
	}
}
