// syscalls related to mac
use std::ffi::{ CString, CStr };
use std::os::raw::{ c_char, c_void };

type VoidPtr = *mut c_void;
type CFTypeRef = VoidPtr;
type CGEventRef = CFTypeRef;
type CGEventSourceRef = VoidPtr;
type VoidFunction = extern "C" fn(VoidPtr, VoidPtr) -> VoidPtr;
type NsrectFunction = extern "C" fn(VoidPtr, VoidPtr) -> NSRect;
type StringFunction = extern "C" fn(VoidPtr, VoidPtr) -> *const c_char;

#[link(name = "objc")]
#[link(name = "AppKit", kind = "framework")]
#[link(name = "Foundation", kind = "framework")]
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> VoidPtr;
    fn sel_registerName(name: *const c_char) -> VoidPtr;
    fn objc_msgSend() -> VoidPtr;

    fn CGEventCreate(source: CGEventSourceRef) -> CGEventRef;

    fn CGEventCreateMouseEvent(
        source: CGEventSourceRef,
        mouseType: CGEventType,
        mouseCursorPosition: CGPoint,
        mouseButton: CGMouseButton,
    ) -> CGEventRef;

    fn CGEventCreateScrollWheelEvent(
        source: CGEventSourceRef,
        units: CGScrollEventUnit,
        wheelCount: u32,
        wheel1: i32, // vertical scroll wheel delta i think
        wheel2: i32, // horizontal i think
    ) -> CGEventRef;

    fn CGEventCreateKeyboardEvent(
        source: CGEventSourceRef,
        virtualKey: CGKeyCode,
        keyDown: bool,
    ) -> CGEventRef;

    fn CGEventSetIntegerValueField(
        event: CGEventRef,
        field: CGEventField,
        value: i64
    ) -> VoidPtr;

    fn CGEventPost(
        tap: CGEventTapLocation,
        event: CGEventRef
    ) -> VoidPtr;

    fn CFRelease(event: CFTypeRef) -> VoidPtr;
    fn CGPreflightPostEventAccess() -> bool;
    fn CGRequestPostEventAccess() -> bool;
}

#[repr(u32)]
#[derive(Clone, Copy, Debug)]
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
    fn from(value: i32) -> CGEventType {
        match value {
            0x201 | 0x203 => CGEventType::LeftMouseDown,
            0x202 => CGEventType::LeftMouseUp,
            0x204 | 0x206 => CGEventType::RightMouseDown,
            0x205 => CGEventType::RightMouseUp,
            0x207 | 0x209 | 0x20B => CGEventType::OtherMouseDown,
            0x208 | 0x20C => CGEventType::OtherMouseUp,
            0x20A | 0x20E => CGEventType::ScrollWheel,
            _ => CGEventType::MouseMove,
        }
    }
}

impl PartialEq for CGEventType {
    fn eq(&self, rhs: &Self) -> bool {
        (*self as u32) == (*rhs as u32)
    }
}

// refer:
// path for the file: /System/Library/Frameworks/Carbon.framework/Versions/A/Frameworks/HIToolbox.framework/Versions/A/Headers/Events.h
// https://github.com/phracker/MacOSX-SDKs/blob/041600eda65c6a668f66cb7d56b7d1da3e8bcc93/MacOSX11.3.sdk/System/Library/Frameworks/Carbon.framework/Versions/A/Frameworks/HIToolbox.framework/Versions/A/Headers/Events.h
// keyboard layout in-dependent keys
#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CGKeyCode {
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
    Delete        = 0x33,   // Backspace on Mac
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
    AnsiSemicolon   = 0x29,
    AnsiEqual       = 0x18,
    AnsiComma       = 0x2B,
    AnsiMinus       = 0x1B,
    AnsiPeriod      = 0x2F,
    AnsiSlash       = 0x2C,
    AnsiGrave       = 0x32,
    AnsiLeftBracket = 0x21,
    AnsiRightBracket= 0x1E,
    AnsiQuote       = 0x27,
    AnsiBackslash   = 0x2A,

    // Numpad
    AnsiKeypad0       = 0x52,
    AnsiKeypad1       = 0x53,
    AnsiKeypad2       = 0x54,
    AnsiKeypad3       = 0x55,
    AnsiKeypad4       = 0x56,
    AnsiKeypad5       = 0x57,
    AnsiKeypad6       = 0x58,
    AnsiKeypad7       = 0x59,
    AnsiKeypad8       = 0x5B,
    AnsiKeypad9       = 0x5C,
    AnsiKeypadMultipl = 0x43,
    AnsiKeypadPlus    = 0x45,
    AnsiKeypadDecimal = 0x41,
    AnsiKeypadMinus   = 0x4E,
    AnsiKeypadDivide  = 0x4B,
    AnsiKeypadEnter   = 0x4C,
    AnsiKeypadClear   = 0x47,
    AnsiKeypadEquals  = 0x51,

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

impl From<i32> for CGKeyCode {
    fn from(vk: i32) -> Self {
        match vk {
            // Modifiers
            0x14 => CGKeyCode::CapsLock,
            0x90 => CGKeyCode::AnsiKeypadClear,
            0x10 | 0xA0 => CGKeyCode::Shift,
            0xA1 => CGKeyCode::RightShift,
            0x11 | 0xA2 => CGKeyCode::Control,
            0xA3 => CGKeyCode::RightControl,
            0x12 | 0xA4 => CGKeyCode::Option,
            0xA5 => CGKeyCode::RightOption,
            0x5B => CGKeyCode::Command,
            0x5C => CGKeyCode::RightCommand,

            // Navigation & Editing
            0x1B => CGKeyCode::Escape,
            0x08 => CGKeyCode::Delete,
            0x09 => CGKeyCode::Tab,
            0x0D => CGKeyCode::Return,
            0x20 => CGKeyCode::Space,
            0x21 => CGKeyCode::PageUp,
            0x22 => CGKeyCode::PageDown,
            0x23 => CGKeyCode::End,
            0x24 => CGKeyCode::Home,
            0x25 => CGKeyCode::LeftArrow,
            0x26 => CGKeyCode::UpArrow,
            0x27 => CGKeyCode::RightArrow,
            0x28 => CGKeyCode::DownArrow,
            0x2D => CGKeyCode::Help,
            0x2E => CGKeyCode::ForwardDelete,
            0x2F => CGKeyCode::Help,

            // Letters
            0x41 => CGKeyCode::AnsiA,
            0x42 => CGKeyCode::AnsiB,
            0x43 => CGKeyCode::AnsiC,
            0x44 => CGKeyCode::AnsiD,
            0x45 => CGKeyCode::AnsiE,
            0x46 => CGKeyCode::AnsiF,
            0x47 => CGKeyCode::AnsiG,
            0x48 => CGKeyCode::AnsiH,
            0x49 => CGKeyCode::AnsiI,
            0x4A => CGKeyCode::AnsiJ,
            0x4B => CGKeyCode::AnsiK,
            0x4C => CGKeyCode::AnsiL,
            0x4D => CGKeyCode::AnsiM,
            0x4E => CGKeyCode::AnsiN,
            0x4F => CGKeyCode::AnsiO,
            0x50 => CGKeyCode::AnsiP,
            0x51 => CGKeyCode::AnsiQ,
            0x52 => CGKeyCode::AnsiR,
            0x53 => CGKeyCode::AnsiS,
            0x54 => CGKeyCode::AnsiT,
            0x55 => CGKeyCode::AnsiU,
            0x56 => CGKeyCode::AnsiV,
            0x57 => CGKeyCode::AnsiW,
            0x58 => CGKeyCode::AnsiX,
            0x59 => CGKeyCode::AnsiY,
            0x5A => CGKeyCode::AnsiZ,

            // Digits
            0x30 => CGKeyCode::Ansi0,
            0x31 => CGKeyCode::Ansi1,
            0x32 => CGKeyCode::Ansi2,
            0x33 => CGKeyCode::Ansi3,
            0x34 => CGKeyCode::Ansi4,
            0x35 => CGKeyCode::Ansi5,
            0x36 => CGKeyCode::Ansi6,
            0x37 => CGKeyCode::Ansi7,
            0x38 => CGKeyCode::Ansi8,
            0x39 => CGKeyCode::Ansi9,

            // OEM
            0xBA => CGKeyCode::AnsiSemicolon,
            0xBB => CGKeyCode::AnsiEqual,
            0xBC => CGKeyCode::AnsiComma,
            0xBD => CGKeyCode::AnsiMinus,
            0xBE => CGKeyCode::AnsiPeriod,
            0xBF => CGKeyCode::AnsiSlash,
            0xC0 => CGKeyCode::AnsiGrave,

            // Numpad
            0x60 => CGKeyCode::AnsiKeypad0,
            0x61 => CGKeyCode::AnsiKeypad1,
            0x62 => CGKeyCode::AnsiKeypad2,
            0x63 => CGKeyCode::AnsiKeypad3,
            0x64 => CGKeyCode::AnsiKeypad4,
            0x65 => CGKeyCode::AnsiKeypad5,
            0x66 => CGKeyCode::AnsiKeypad6,
            0x67 => CGKeyCode::AnsiKeypad7,
            0x68 => CGKeyCode::AnsiKeypad8,
            0x69 => CGKeyCode::AnsiKeypad9,
            0x6A => CGKeyCode::AnsiKeypadMultipl,
            0x6B => CGKeyCode::AnsiKeypadPlus,
            0x6C => CGKeyCode::AnsiKeypadDecimal,
            0x6D => CGKeyCode::AnsiKeypadMinus,
            0x6E => CGKeyCode::AnsiKeypadDecimal,
            0x6F => CGKeyCode::AnsiKeypadDivide,

            // Function
            0x70 => CGKeyCode::F1,
            0x71 => CGKeyCode::F2,
            0x72 => CGKeyCode::F3,
            0x73 => CGKeyCode::F4,
            0x74 => CGKeyCode::F5,
            0x75 => CGKeyCode::F6,
            0x76 => CGKeyCode::F7,
            0x77 => CGKeyCode::F8,
            0x78 => CGKeyCode::F9,
            0x79 => CGKeyCode::F10,
            0x7A => CGKeyCode::F11,
            0x7B => CGKeyCode::F12,

            // No Mac equivalent
            0x29 | 0x2A | 0x2B | 0x2C
            | 0xB0 | 0xB1 | 0xB2 | 0xB3 =>
                unimplemented!("No CGKeyCode equivalent"),

            _ => unimplemented!("Unknown Windows VK: 0x{:X}", vk),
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

#[repr(u32)]
#[derive(Clone, Copy, Debug)]
enum CGScrollEventUnit {
  Pixel = 0,
  Line = 1,
}

#[repr(u32)]
#[derive(Copy, Clone, Debug)]
enum CGEventTapLocation {
    CGHIDEventTap = 0,
    CGSessionEventTap = 1,
    CGAnnotatedSessionEventTap = 2,
}

#[repr(u32)]
#[derive(Copy, Clone, Debug)]
enum CGEventField {
    MouseClickState = 1,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct CGPoint {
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

pub fn mouse_event(x: f64, y: f64, event_type: i32, wheel_delta: i32) {
    unsafe {
        if !CGPreflightPostEventAccess() {
            CGRequestPostEventAccess();
        }
        let event_type_enum = CGEventType::from(event_type);
        let event = match event_type_enum {
            CGEventType::ScrollWheel => create_scroll_wheel_event(x, y, event_type, wheel_delta),
            _ => create_mouse_event(x, y, event_type),
        };
        CGEventPost(
            CGEventTapLocation::CGHIDEventTap,
            event
        );
        CFRelease(event);
    }
}

unsafe fn create_scroll_wheel_event(x: f64, y: f64, event_type: i32, wheel_delta: i32) -> CGEventRef {
    let mouse_button_type = CGEventType::from(event_type);
    let is_horizontal_scroll = mouse_button_type == CGEventType::from(event_type - 4);
    if is_horizontal_scroll {
        CGEventCreateScrollWheelEvent(
            core::ptr::null_mut(),
            CGScrollEventUnit::Pixel,
            2,
            0,
            wheel_delta
        )
    } else {
        CGEventCreateScrollWheelEvent(
            core::ptr::null_mut(),
            CGScrollEventUnit::Pixel,
            1,
            wheel_delta,
            0
        )
    }
}

unsafe fn create_mouse_event(x: f64, y: f64, event_type: i32) -> CGEventRef {
    let mouse_button_type = CGEventType::from(event_type);
    let mouse_event = CGEventCreateMouseEvent(
        core::ptr::null_mut(),
        mouse_button_type,
        CGPoint {x: x, y: y},
        CGMouseButton::from(CGMouseButton::MouseButtonCenter),
    );

    let is_double_click = mouse_button_type == CGEventType::from(event_type - 2);
    if is_double_click {
        CGEventSetIntegerValueField(
            mouse_event,
            CGEventField::MouseClickState,
            2,
        );
    }
    mouse_event
}

pub fn keyboard_event(key: i32, is_key_down: bool) {
    unsafe {
        let keyboard_event = CGEventCreateKeyboardEvent(
            core::ptr::null_mut(),
            CGKeyCode::from(key),
            is_key_down,
        );

        CGEventPost(
            CGEventTapLocation::CGHIDEventTap,
            keyboard_event,
        );
        CFRelease(keyboard_event);
    }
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
