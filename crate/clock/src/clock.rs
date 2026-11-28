use core::time::Duration;
use std::thread;

use jiff::Zoned;

pub trait Clock {
	fn now(&self) -> Zoned;
	fn sleep(&self, duration: Duration);
}

#[derive(Clone, Copy, Debug)]
pub struct SystemClock;

impl Clock for SystemClock {
	fn now(&self) -> Zoned {
		Zoned::now()
	}

	fn sleep(&self, duration: Duration) {
		thread::sleep(duration);
	}
}
