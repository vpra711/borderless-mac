mod darwin;

pub fn get_host_name() -> String {
    darwin::get_process_info().2
}

pub fn get_user_name() -> String {
    darwin::get_process_info().0
}

pub fn get_full_user_name() -> String {
    darwin::get_process_info().1
}

pub fn get_screen_size() -> (i32, i32) {
    let screen = darwin::get_screen_size();
    (screen.size.width as i32, screen.size.height as i32)
}

pub fn mouse_move(x: i32, y: i32) {
    darwin::mouse_move(x as f64, y as f64)
}

pub fn mouse_button_down() {

}

pub fn get_remote_host_name() -> String {
    String::new()
}
