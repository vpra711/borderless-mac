mod configuration;
mod network;
mod hashing;
mod syscalls;
mod logger;
mod threadpool;
mod mouse;
mod keyboard;
mod package;
mod clipboard;

use std::sync::{
    LazyLock, RwLock, Arc
};

use network::*;
use syscalls::*;
use threadpool::*;
use configuration::*;
use logger::*;
use mouse::MAX_SCREEN_SIZE;

static THREADPOOL: LazyLock<Threadpool> = LazyLock::new(|| Threadpool::new(10));
static SYSTEM_CONFIG: LazyLock<SystemConfiguration> = LazyLock::new(|| get_system_config());
static APP_CONFIG: LazyLock<Arc<RwLock<ApplicationConfiguration>>> = LazyLock::new(|| get_application_config());

fn main() {
    THREADPOOL.execute(|| {
        syscalls::start_hid_observer();
    });
    start_service();
}

fn get_system_config() -> SystemConfiguration {
    let system_name = get_system_name();
    let host_id = rand::random();
    let screen_size = get_screen_size();
    let screen_size_normalized = Rectangle {
        width: MAX_SCREEN_SIZE / screen_size.width,
        height: MAX_SCREEN_SIZE / screen_size.height
    };
    let config = SystemConfiguration {
        user_name: system_name.0,
        host_name: system_name.1,
        host_id,
        screen_size,
        screen_size_normalized
    };
    Log::info(format!("system config: {:?}", config).as_str());
    config
}

fn get_application_config() -> Arc<RwLock<ApplicationConfiguration>> {
    let config = ApplicationConfiguration {
        key: String::from("mnopmnopmnopmnop")
    };
    Arc::new(RwLock::new(config))
}
