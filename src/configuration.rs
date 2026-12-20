// sysetem and application configuration

#[derive(Clone, Debug)]
pub struct SystemConfiguration {
    pub user_name: String,
    pub host_name: String,
	pub host_id: u32,
    pub screen_size: (i32, i32),
    pub screen_size_normalized: (i32, i32),
}

#[derive(Clone, Debug)]
pub struct ApplicationConfiguration {
    pub key: String,
}
