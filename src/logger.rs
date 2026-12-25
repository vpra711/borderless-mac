// logger
// macro_rules! success {
// 	($message: expr) => {
// 	    println!(r#"\[\e[38;2;0;0;200msuccess: {}\e[0m\]"#, message);
// 	};
// }

// macro_rules! lerror {
// 	($message: expr) => {
// 	    println!(r#"\[\e[38;2;200;0;0msuccess: {}\e[0m\]"#, message);
// 	};
// }

// macro_rules! info {
// 	($message: expr) => {
// 	    println!(r#"\[\e[38;2;200;200;0msuccess: {}\e[0m\]"#, message);
// 	};
// }

// pub(crate) use success;
// pub(crate) use lerror;
// pub(crate) use info;

pub struct Log {}

impl Log {
	pub fn success(message: &str) {
        println!("\x1b\x5b38;2;0;200;0msuccess: {}\x1b\x5b0m", message);
	}

	pub fn error(message: &str) {
		println!("\x1b\x5b38;2;200;0;0merror: {}\x1b\x5b0m", message);
	}

	pub fn warn(message: &str) {
		println!("\x1b\x5b38;2;200;200;0mwarning: {}\x1b\x5b0m", message);
	}

	pub fn info(message: &str) {
		println!("info: {}", message);
	}
}
