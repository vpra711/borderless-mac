// sysetem and application configuration

#[derive(Clone, Debug)]
pub struct SystemConfiguration {
    pub user_name: String,
    pub host_name: String,
	pub host_id: u32,
    pub screen_size: Rectangle,
    pub screen_size_normalized: Rectangle,
}

#[derive(Clone, Copy, Debug)]
pub struct Rectangle {
    pub width: i32,
    pub height: i32
}

#[derive(Clone, Debug)]
pub struct ApplicationConfiguration {
    pub key: String,
}
