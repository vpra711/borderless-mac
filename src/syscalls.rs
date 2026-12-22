// compatibility layer for OS
mod darwin;

use crate::configuration::Rectangle;

pub fn get_host_name() -> String {
    darwin::get_process_info().2
}

pub fn get_user_name() -> String {
    darwin::get_process_info().0
}

pub fn get_full_user_name() -> String {
    darwin::get_process_info().1
}

pub fn get_screen_size() -> Rectangle {
    let screen = darwin::get_screen_size();
    Rectangle {
        width: screen.size.width as i32,
        height: screen.size.height as i32
    }
}

pub fn mouse_event(x: i32, y: i32, event_type: i32, wheel_delta: i32) {
    darwin::mouse_event(x as f64, y as f64, event_type, wheel_delta);
}

pub fn keyboard_event(key: i32, flags: i32) {
    darwin::keyboard_event(key, flags);
}

pub fn get_remote_host_name() -> String {
    String::new()
}
