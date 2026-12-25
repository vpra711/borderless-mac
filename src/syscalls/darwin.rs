// syscalls related to mac
use std::ffi::{ CString, CStr };
use std::os::raw::{ c_char, c_void };
use std::sync::atomic::{
    AtomicBool,
    Ordering
};
use crate::logger::*;

type VoidPtr = *mut c_void;
type CFTypeRef = VoidPtr;
type CGEventRef = CFTypeRef;
type CGEventSourceRef = VoidPtr;

type MachPort = u32;
type IOService = u32;
type TaskPort = u32;
type IOConnect = u32;
type KernReturn = i32;
type CFMutableDictionaryRef = VoidPtr;

type VoidFunction = extern "C" fn(VoidPtr, VoidPtr) -> VoidPtr;
type NsrectFunction = extern "C" fn(VoidPtr, VoidPtr) -> NSRect;
type StringFunction = extern "C" fn(VoidPtr, VoidPtr) -> *const c_char;

#[link(name = "objc")]
#[link(name = "AppKit", kind = "framework")]
#[link(name = "Foundation", kind = "framework")]
#[link(name = "CoreGraphics", kind = "framework")]
#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> VoidPtr;
    fn sel_registerName(name: *const c_char) -> VoidPtr;
    fn objc_msgSend() -> VoidPtr;

    fn CGEventCreateMouseEvent(
        source: CGEventSourceRef,
        mouse_type: CGEventType,
        mouse_cursor_position: CGPoint,
        mouse_button: CGMouseButton,
    ) -> CGEventRef;

    fn CGEventCreateScrollWheelEvent(
        source: CGEventSourceRef,
        units: u32, // CGScrollEventUnit
        wheel_count: u32,
        wheel1: i32, // vertical scroll wheel delta i think
        wheel2: i32, // horizontal i think
    ) -> CGEventRef;

    fn CGEventCreateKeyboardEvent(
        source: CGEventSourceRef,
        virtual_key: CGKeyCode,
        key_down: bool,
    ) -> CGEventRef;

    fn CGEventGetFlags(event: CGEventRef) -> u64;

    fn CGEventSetFlags(
        event: CGEventRef,
        flags: u64,
    ) -> VoidPtr;

    fn CGEventPost(
        tap: u32, // CGEventTapLocation
        event: CGEventRef
    ) -> VoidPtr;

    fn CFRelease(event: CFTypeRef) -> VoidPtr;
    fn CGPreflightPostEventAccess() -> bool;
    fn CGRequestPostEventAccess() -> bool;

    fn IOServiceMatching(name: *const c_char) -> CFMutableDictionaryRef;
    fn IOServiceGetMatchingService(
        main_port: MachPort,
        matching: CFMutableDictionaryRef
    ) -> IOService;

    // kern_return_t is a int
    fn IOServiceOpen(
    	service: IOService,
    	owning_task: TaskPort,
    	r#type: u32,
    	connect: *mut IOConnect,
    ) -> KernReturn;

    fn IOServiceClose(service: IOService) -> KernReturn;

    fn IOHIDGetModifierLockState(
        handle: IOConnect,
        selector: i32,
        state: *mut bool,
    ) -> KernReturn;

    fn IOHIDSetModifierLockState(
        connect: IOConnect,
        selector: i32,
        state: bool,
    ) -> KernReturn;

    static mach_task_self_: u32;
}

static IS_LEFT_MOUSE_BUTTON_DOWN: AtomicBool = AtomicBool::new(false);
static IS_RIGHT_MOUSE_BUTTON_DOWN: AtomicBool = AtomicBool::new(false);
static IS_OTHER_MOUSE_BUTTON_DOWN: AtomicBool = AtomicBool::new(false);
pub fn mouse_event(x: f64, y: f64, event_type: i32, wheel_delta: i32) {
    unsafe {
        if !CGPreflightPostEventAccess() {
            CGRequestPostEventAccess();
        }
        let event = CGEventType::from(event_type);
        let mouse_button = CGMouseButton::from(event_type);

        let event = match event {
            CGEventType::MouseMove => {
                let event = if IS_LEFT_MOUSE_BUTTON_DOWN.load(Ordering::Relaxed) {
                    CGEventType::LeftMouseDragged
                } else if IS_RIGHT_MOUSE_BUTTON_DOWN.load(Ordering::Relaxed) {
                    CGEventType::RightMouseDragged
                } else if IS_OTHER_MOUSE_BUTTON_DOWN.load(Ordering::Relaxed) {
                    CGEventType::OtherMouseDragged
                } else {
                    // INFO: just a precaution
                    IS_LEFT_MOUSE_BUTTON_DOWN.store(false, Ordering::Relaxed);
                    IS_RIGHT_MOUSE_BUTTON_DOWN.store(false, Ordering::Relaxed);
                    IS_OTHER_MOUSE_BUTTON_DOWN.store(false, Ordering::Relaxed);
                    event
                };
                CGEventCreateMouseEvent(
                    core::ptr::null_mut(),
                    event,
                    CGPoint {x, y},
                    mouse_button
                )
            },
            CGEventType::LeftMouseDown => {
                IS_LEFT_MOUSE_BUTTON_DOWN.store(true, Ordering::Relaxed);
                CGEventCreateMouseEvent(
                    core::ptr::null_mut(),
                    event,
                    CGPoint {x, y},
                    mouse_button
                )
            },
            CGEventType::RightMouseDown => {
                IS_RIGHT_MOUSE_BUTTON_DOWN.store(true, Ordering::Relaxed);
                CGEventCreateMouseEvent(
                    core::ptr::null_mut(),
                    event,
                    CGPoint {x, y},
                    mouse_button
                )
            },
            CGEventType::OtherMouseDown => {
                IS_OTHER_MOUSE_BUTTON_DOWN.store(true, Ordering::Relaxed);
                CGEventCreateMouseEvent(
                    core::ptr::null_mut(),
                    event,
                    CGPoint {x, y},
                    mouse_button
                )
            },
            CGEventType::ScrollWheel => {
                let is_horizontal_scroll = event == CGEventType::from(event_type - 4);
                if is_horizontal_scroll {
                    CGEventCreateScrollWheelEvent(
                        core::ptr::null_mut(),
                        0,
                        2,
                        0,
                        wheel_delta
                    )
                } else {
                    CGEventCreateScrollWheelEvent(
                        core::ptr::null_mut(),
                        0,
                        1,
                        wheel_delta,
                        0
                    )
                }
            },
            _ => {
                // INFO: just a precaution
                // what if all the mouse buttons are down and received up event for any one button?
                // nobody clicks all the mouse buttons and drags - can be ignored for now.
                IS_LEFT_MOUSE_BUTTON_DOWN.store(false, Ordering::Relaxed);
                IS_RIGHT_MOUSE_BUTTON_DOWN.store(false, Ordering::Relaxed);
                IS_OTHER_MOUSE_BUTTON_DOWN.store(false, Ordering::Relaxed);
                CGEventCreateMouseEvent(
                    core::ptr::null_mut(),
                    event,
                    CGPoint {x, y},
                    mouse_button
                )
            }
        };
        CGEventPost(
            0,
            event
        );
        CFRelease(event);
    }
}

pub fn keyboard_event(key: i32, flags: i32) {
    unsafe {
        let Ok(key) = CGKeyCode::try_from(key) else {
            Log::error("darwin: unknown mac os virtual key");
            return
        };
        Log::info(format!("darwin: key: {:?}", key).as_str());
        const LLKHF_UP: i32 = 0x80;
        let is_key_down = flags & LLKHF_UP == 0;

        if key == CGKeyCode::CapsLock {
            if is_key_down {
                handle_caps_lock_event();
            }
            return
        }

        let keyboard_event = CGEventCreateKeyboardEvent(
            core::ptr::null_mut(),
            key,
            is_key_down,
        );
        let mut flags = CGEventGetFlags(keyboard_event);

        // darwin sets these masks for numpads and arrow keys
        // because the keys are in the function-key range
        // help and alphashift stateles masks are useless as of now
        flags &= !(CGEventFlags::HELPMASK as u64);
        flags &= !(CGEventFlags::SECONDARYFNMASK as u64);
        flags &= !(CGEventFlags::ALPHASHIFT_STATELESS_MASK as u64);

        CGEventSetFlags(
            keyboard_event,
            flags,
        );
        CGEventPost(
            0,
            keyboard_event,
        );
        CFRelease(keyboard_event);
    }
}

const HID_SYSTEM_CLASS: &CStr = c"IOHIDSystem";
const CAPSLOCK_SELECTOR: i32 = 0x00000001;
unsafe fn handle_caps_lock_event() {
    let cf_dictionary = IOServiceMatching(HID_SYSTEM_CLASS.as_ptr());
    let io_service = IOServiceGetMatchingService(
        0,
        cf_dictionary
    );
    let mut io_connect: IOConnect = 0;
    let result = IOServiceOpen(
        io_service,
        mach_task_self_,
        1,
        &mut io_connect
    );
    Log::info(format!("io service open return status: {}", result).as_str());

    let mut caps_lock_state = false;
    let result = IOHIDGetModifierLockState(io_connect, CAPSLOCK_SELECTOR, &mut caps_lock_state);
    Log::info(format!("hid get return status: {:?}", result).as_str());
    Log::info(format!("caps lock state: {:?}", caps_lock_state).as_str());

    caps_lock_state = !caps_lock_state;
    let result = IOHIDSetModifierLockState(io_connect, CAPSLOCK_SELECTOR, caps_lock_state);
    Log::info(format!("hid set return status: {:?}", result).as_str());
    Log::info(format!("caps lock state: {:?}", caps_lock_state).as_str());

    let result = IOServiceClose(io_service);
    Log::info(format!("io service close return status: {}", result).as_str());
}

pub fn get_screen_size() -> NSRect {
    unsafe {
        // name of the objc members/unit which are present in AppKit framework
        let nsscreen_class = CString::new("NSScreen").unwrap();
        let screen_property = CString::new("mainScreen").unwrap();
        let frame_property = CString::new("frame").unwrap();

        // a function pointer is created, it points to the objc_msgSend runtime function.
        // we're interpreting it with transmute, so that rust knows its a callable function.
        // objc_msgSend is a dispatcher, it dispatches our call to the receiver and
        // returns the result.
        let dispatcher: VoidFunction = std::mem::transmute(objc_msgSend as *const ());

        // creating a objc signature so that rust know it can point
        // and get the object pointer by matching the signature.
        // we need NSScreen class object to use as receiver so that we can get it screen size
        let receiver: VoidPtr = objc_getClass(nsscreen_class.as_ptr());

        // mainScreen method lookup in NSScreen.
        // it looksup the unit with same signature and returns the object pointer by executing it.
        let main_screen_property_pointer: VoidPtr = dispatcher(receiver, sel_registerName(screen_property.as_ptr()));

        // since, the return type of frame is NSRect,
        // we cannot use the same dispatcher which signaure is (void, void) -> void.
        // we must use and match the actual ABI.
        // so, creating another dispatcher with (void, void) -> NSRect signature.
        let frame_dispatcher: NsrectFunction = std::mem::transmute(objc_msgSend as *const ());

        // we already have a object pointer to NSScreen.mainScreen,
        // looking the signature and returns the result by executing NSScreen.mainScreen.frame
        frame_dispatcher(main_screen_property_pointer, sel_registerName(frame_property.as_ptr()))
    }
}

pub fn get_process_info() -> (String, String, String) {
    unsafe {
        let nsprocess_info_class = CString::new("NSProcessInfo").unwrap();
        let process_info_property = CString::new("processInfo").unwrap();
        let username_property = CString::new("userName").unwrap();
        let full_username_property = CString::new("fullUserName").unwrap();
        let hostname = CString::new("hostName").unwrap();
        let utf8_property = CString::new("UTF8String").unwrap();

        let dispatcher: VoidFunction = std::mem::transmute(objc_msgSend as *const());
        let receiver: VoidPtr = objc_getClass(nsprocess_info_class.as_ptr());
        let process_info_receiver = dispatcher(receiver, sel_registerName(process_info_property.as_ptr()));

        let username_dispatcher: VoidFunction = std::mem::transmute(objc_msgSend as *const());

        let username_receiver = username_dispatcher(process_info_receiver, sel_registerName(username_property.as_ptr()));

        let full_username_receiver = username_dispatcher(process_info_receiver, sel_registerName(full_username_property.as_ptr()));

        let host_name_receiver = username_dispatcher(process_info_receiver, sel_registerName(hostname.as_ptr()));

        let utf8_dispatcher: StringFunction = std::mem::transmute(objc_msgSend as *const());
        let username_raw_data = utf8_dispatcher(username_receiver, sel_registerName(utf8_property.as_ptr()));
        let full_username_raw_data = utf8_dispatcher(full_username_receiver, sel_registerName(utf8_property.as_ptr()));
        let host_name_raw_data = utf8_dispatcher(host_name_receiver, sel_registerName(utf8_property.as_ptr()));

        (
            String::from(CStr::from_ptr(username_raw_data).to_str().unwrap()),
            String::from(CStr::from_ptr(full_username_raw_data).to_str().unwrap()),
            String::from(CStr::from_ptr(host_name_raw_data).to_str().unwrap())
        )
    }
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq)]
enum CGEventType {
    // mouse events
    LeftMouseDown = 1,
    LeftMouseUp = 2,
    RightMouseDown = 3,
    RightMouseUp = 4,
    MouseMove = 5,
    LeftMouseDragged = 6,
    RightMouseDragged = 7,

    // keyboard events
    KeyDown = 10,
    KeyUp = 11,
    FlagsChanged = 12,

    // Specialized control devices
    ScrollWheel = 22,
    TabletPointer = 23,
    TabletProximity = 24,
    OtherMouseDown = 25,
    OtherMouseUp = 26,
    OtherMouseDragged = 27,
}

impl From<i32> for CGEventType {
    fn from(value: i32) -> Self {
        match value {
            0x201 | 0x203 => Self::LeftMouseDown,
            0x202 => Self::LeftMouseUp,
            0x204 | 0x206 => Self::RightMouseDown,
            0x205 => Self::RightMouseUp,
            0x207 | 0x209 | 0x20B => Self::OtherMouseDown,
            0x208 | 0x20C => Self::OtherMouseUp,
            0x20A | 0x20E => Self::ScrollWheel,
            _ => Self::MouseMove,
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, Debug)]
enum CGMouseButton {
    MouseButtonLeft = 0,
    MouseButtonRight = 1,
    MouseButtonCenter = 2,
}

impl From<i32> for CGMouseButton {
    fn from(value: i32) -> Self {
        match value {
            0x204 | 0x205 | 0x206 => Self::MouseButtonRight,
            0x207 | 0x208 | 0x20B | 0x20C => Self::MouseButtonCenter,
            _ => Self::MouseButtonLeft,
        }
    }
}

// refer:
// path for the file: /System/Library/Frameworks/Carbon.framework/Versions/A/Frameworks/HIToolbox.framework/Versions/A/Headers/Events.h
// https://github.com/phracker/MacOSX-SDKs/blob/041600eda65c6a668f66cb7d56b7d1da3e8bcc93/MacOSX11.3.sdk/System/Library/Frameworks/Carbon.framework/Versions/A/Frameworks/HIToolbox.framework/Versions/A/Headers/Events.h
// keyboard layout in-dependent keys
#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CGKeyCode {
    // Modifiers
    Command       = 0x37,
    RightCommand  = 0x36,
    Shift         = 0x38,
    RightShift    = 0x3C,
    Control       = 0x3B,
    RightControl  = 0x3E,
    Option        = 0x3A,
    RightOption   = 0x3D,
    CapsLock      = 0x39,
    Function      = 0x3F,

    // Navigation & Editing
    Escape        = 0x35,
    Delete        = 0x33, // Backspace on Mac
    Tab           = 0x30,
    Return        = 0x24,
    Space         = 0x31,
    PageUp        = 0x74,
    PageDown      = 0x79,
    End           = 0x77,
    Home          = 0x73,
    LeftArrow     = 0x7B,
    UpArrow       = 0x7E,
    RightArrow    = 0x7C,
    DownArrow     = 0x7D,
    Help          = 0x72,
    ForwardDelete = 0x75,

    // Letters
    AnsiA = 0x00, AnsiB = 0x0B, AnsiC = 0x08, AnsiD = 0x02, AnsiE = 0x0E,
    AnsiF = 0x03, AnsiG = 0x05, AnsiH = 0x04, AnsiI = 0x22, AnsiJ = 0x26,
    AnsiK = 0x28, AnsiL = 0x25, AnsiM = 0x2E, AnsiN = 0x2D, AnsiO = 0x1F,
    AnsiP = 0x23, AnsiQ = 0x0C, AnsiR = 0x0F, AnsiS = 0x01, AnsiT = 0x11,
    AnsiU = 0x20, AnsiV = 0x09, AnsiW = 0x0D, AnsiX = 0x07, AnsiY = 0x10,
    AnsiZ = 0x06,

    // Digits
    Ansi0 = 0x1D, Ansi1 = 0x12, Ansi2 = 0x13, Ansi3 = 0x14, Ansi4 = 0x15,
    Ansi5 = 0x17, Ansi6 = 0x16, Ansi7 = 0x1A, Ansi8 = 0x1C, Ansi9 = 0x19,

    // Punctuation
    AnsiSemicolon    = 0x29,
    AnsiEqual        = 0x18,
    AnsiComma        = 0x2B,
    AnsiMinus        = 0x1B,
    AnsiPeriod       = 0x2F,
    AnsiSlash        = 0x2C,
    AnsiGrave        = 0x32,
    AnsiLeftBracket  = 0x21,
    AnsiRightBracket = 0x1E,
    AnsiQuote        = 0x27,
    AnsiBackslash    = 0x2A,
    IsoSection       = 0x0A, // Optional: ISO keyboards (VK_OEM_102)

    // Numpad
    AnsiKeypad0        = 0x52,
    AnsiKeypad1        = 0x53,
    AnsiKeypad2        = 0x54,
    AnsiKeypad3        = 0x55,
    AnsiKeypad4        = 0x56,
    AnsiKeypad5        = 0x57,
    AnsiKeypad6        = 0x58,
    AnsiKeypad7        = 0x59,
    AnsiKeypad8        = 0x5B,
    AnsiKeypad9        = 0x5C,
    AnsiKeypadMultiply = 0x43,
    AnsiKeypadPlus     = 0x45,
    AnsiKeypadDecimal  = 0x41,
    AnsiKeypadMinus    = 0x4E,
    AnsiKeypadDivide   = 0x4B,
    AnsiKeypadEnter    = 0x4C,
    AnsiKeypadClear    = 0x47,
    AnsiKeypadEquals   = 0x51,

    // Function
    F1  = 0x7A, F2  = 0x78, F3  = 0x63, F4  = 0x76,
    F5  = 0x60, F6  = 0x61, F7  = 0x62, F8  = 0x64,
    F9  = 0x65, F10 = 0x6D, F11 = 0x67, F12 = 0x6F,
    F13 = 0x69, F14 = 0x6B, F15 = 0x71, F16 = 0x6A,
    F17 = 0x40, F18 = 0x4F, F19 = 0x50, F20 = 0x5A,

    // Volume
    VolumeUp   = 0x48,
    VolumeDown = 0x49,
    Mute       = 0x4A,
}

impl TryFrom<i32> for CGKeyCode {
    type Error = i32;
    fn try_from(vk: i32) -> Result<Self, Self::Error> {
        let key = match vk {
            // Modifiers
            0x14 => Self::CapsLock,
            0x0C | 0x90 => Self::AnsiKeypadClear,
            0x10 | 0xA0 => Self::Shift,
            0xA1 => Self::RightShift,
            0x11 | 0xA2 => Self::Control,
            0xA3 => Self::RightControl,
            0x12 | 0xA4 => Self::Option,
            0xA5 => Self::RightOption,
            0x5B => Self::Command,
            0x5C => Self::RightCommand,

            // Navigation & Editing
            0x1B => Self::Escape,
            0x08 => Self::Delete,
            0x09 => Self::Tab,
            0x0D => Self::Return,
            0x20 => Self::Space,
            0x21 => Self::PageUp,
            0x22 => Self::PageDown,
            0x23 => Self::End,
            0x24 => Self::Home,
            0x2D | 0x2F => Self::Help,
            0x2E => Self::ForwardDelete,
            0x25 => Self::LeftArrow,
            0x26 => Self::UpArrow,
            0x27 => Self::RightArrow,
            0x28 => Self::DownArrow,

            // Letters
            0x41 => Self::AnsiA, 0x42 => Self::AnsiB, 0x43 => Self::AnsiC, 0x44 => Self::AnsiD,
            0x45 => Self::AnsiE, 0x46 => Self::AnsiF, 0x47 => Self::AnsiG, 0x48 => Self::AnsiH,
            0x49 => Self::AnsiI, 0x4A => Self::AnsiJ, 0x4B => Self::AnsiK, 0x4C => Self::AnsiL,
            0x4D => Self::AnsiM, 0x4E => Self::AnsiN, 0x4F => Self::AnsiO, 0x50 => Self::AnsiP,
            0x51 => Self::AnsiQ, 0x52 => Self::AnsiR, 0x53 => Self::AnsiS, 0x54 => Self::AnsiT,
            0x55 => Self::AnsiU, 0x56 => Self::AnsiV, 0x57 => Self::AnsiW, 0x58 => Self::AnsiX,
            0x59 => Self::AnsiY, 0x5A => Self::AnsiZ,

            // Digits
            0x30 => Self::Ansi0, 0x31 => Self::Ansi1, 0x32 => Self::Ansi2, 0x33 => Self::Ansi3,
            0x34 => Self::Ansi4, 0x35 => Self::Ansi5, 0x36 => Self::Ansi6, 0x37 => Self::Ansi7,
            0x38 => Self::Ansi8, 0x39 => Self::Ansi9,

            // OEM / Punctuation (US ANSI)
            0xBA => Self::AnsiSemicolon,
            0xBB => Self::AnsiEqual,
            0xBC => Self::AnsiComma,
            0xBD => Self::AnsiMinus,
            0xBE => Self::AnsiPeriod,
            0xBF => Self::AnsiSlash,
            0xC0 => Self::AnsiGrave,
            0xDB => Self::AnsiLeftBracket,
            0xDC => Self::AnsiBackslash,
            0xDD => Self::AnsiRightBracket,
            0xDE => Self::AnsiQuote,
            0xE2 => Self::IsoSection,

            // Numpad
            0x60 => Self::AnsiKeypad0, 0x61 => Self::AnsiKeypad1, 0x62 => Self::AnsiKeypad2,
            0x63 => Self::AnsiKeypad3, 0x64 => Self::AnsiKeypad4, 0x65 => Self::AnsiKeypad5,
            0x66 => Self::AnsiKeypad6, 0x67 => Self::AnsiKeypad7, 0x68 => Self::AnsiKeypad8,
            0x69 => Self::AnsiKeypad9,
            0x6A => Self::AnsiKeypadMultiply,
            0x6B => Self::AnsiKeypadPlus,
            0x6C | 0x6E => Self::AnsiKeypadDecimal,
            0x6D => Self::AnsiKeypadMinus,
            0x6F => Self::AnsiKeypadDivide,

            // Function
            0x70 => Self::F1,  0x71 => Self::F2,  0x72 => Self::F3,  0x73 => Self::F4,
            0x74 => Self::F5,  0x75 => Self::F6,  0x76 => Self::F7,  0x77 => Self::F8,
            0x78 => Self::F9,  0x79 => Self::F10, 0x7A => Self::F11, 0x7B => Self::F12,
            0x7C => Self::F13, 0x7D => Self::F14, 0x7E => Self::F15, 0x7F => Self::F16,
            0x80 => Self::F17, 0x81 => Self::F18, 0x82 => Self::F19, 0x83 => Self::F20,

            // Volume
            0xAD => Self::Mute,
            0xAE => Self::VolumeDown,
            0xAF => Self::VolumeUp,

            _ => return Err(vk),
        };
        Ok(key)
    }
}

// impl CGKeyCode {
//     fn is_modifier_key(self) -> bool {
//         match self {
//             Self::Command | Self::RightCommand |
//             Self::Shift | Self::RightShift |
//             Self::Control | Self::RightControl |
//             Self::Option | Self::RightOption |
//             Self::Function => true,
//             _ => false,
//         }
//     }
// }

// device-indepent modifier key-bits
#[repr(u64)]
#[derive(Clone, Copy, Debug)]
enum CGEventFlags {
    AlphaShift = 0x00010000,
    Shift = 0x00020000,
    Control = 0x00040000,
    Alternate = 0x00080000,
    Command = 0x00100000,
    NumericPad = 0x00200000,
    HELPMASK = 0x00400000,
    SECONDARYFNMASK = 0x00800000,
    ALPHASHIFT_STATELESS_MASK = 0x01000000
}

impl CGEventFlags {
    fn values() -> [CGEventFlags; 9] {
        [
            Self::AlphaShift,
            Self::Shift,
            Self::Control,
            Self::Alternate,
            Self::Command,
            Self::NumericPad,
            Self::HELPMASK,
            Self::SECONDARYFNMASK,
            Self::ALPHASHIFT_STATELESS_MASK
        ]
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
struct CGPoint {
    x: f64,
    y: f64
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct NSPoint {
    x: f64,
    y: f64
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct NSSize {
    pub width: f64,
    pub height: f64
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct NSRect {
    origin: NSPoint,
    pub size: NSSize
}
