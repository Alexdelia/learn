use core::time::Duration;
use std::thread;

use jiff::ZonedDateTime;

pub trait Clock {
	fn now(&self) -> ZonedDateTime;
	fn sleep(&self, duration: Duration);
}

#[derive(Clone, Copy, Debug)]
pub struct SystemClock;

impl Clock for SystemClock {
	fn now(&self) -> ZonedDateTime {
		ZonedDateTime::now()
	}

	fn sleep(&self, duration: Duration) {
		thread::sleep(duration);
	}
}
