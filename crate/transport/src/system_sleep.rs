use core::time::Duration;
use std::thread;

use crate::sleep::Sleep;

#[derive(Clone, Copy, Debug)]
pub struct SystemSleep;

impl Sleep for SystemSleep {
	fn sleep(&self, duration: Duration) {
		thread::sleep(duration);
	}
}
