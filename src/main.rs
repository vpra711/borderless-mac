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
use mouse::MAX_SCREEN_SIZE;

static THREADPOOL: LazyLock<Threadpool> = LazyLock::new(|| Threadpool::new(10));
static SYSTEM_CONFIG: LazyLock<SystemConfiguration> = LazyLock::new(|| get_system_config());
static APP_CONFIG: LazyLock<Arc<RwLock<ApplicationConfiguration>>> = LazyLock::new(|| get_application_config());

fn main() {
    start_service();
}

fn get_system_config() -> SystemConfiguration {
    let screen = get_screen_size();
    SystemConfiguration {
        user_name: get_user_name(),
        host_name: get_host_name(),
        host_id: rand::random(),
        screen_size: screen,
        screen_size_normalized: Rectangle {
            width: MAX_SCREEN_SIZE / screen.width,
            height: MAX_SCREEN_SIZE / screen.height
        }
    }
}

fn get_application_config() -> Arc<RwLock<ApplicationConfiguration>> {
    let config = ApplicationConfiguration {
        key: String::from("mnopmnopmnopmnop")
    };
    Arc::new(RwLock::new(config))
}
