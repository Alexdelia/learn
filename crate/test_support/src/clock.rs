use core::cell::RefCell;
use core::time::Duration;

use clock::Clock;
use jiff::Zoned;

#[derive(Clone, Debug)]
pub struct FakeClock {
	sleep_list: RefCell<Vec<Duration>>,
	zoned: Zoned,
}

impl FakeClock {
	#[must_use]
	pub const fn at(zoned: Zoned) -> Self {
		Self {
			sleep_list: RefCell::new(Vec::new()),
			zoned,
		}
	}

	#[must_use]
	pub fn sleep_list(&self) -> Vec<Duration> {
		self.sleep_list.borrow().clone()
	}
}

impl Clock for FakeClock {
	fn now(&self) -> Zoned {
		self.zoned.clone()
	}

	fn sleep(&self, duration: Duration) {
		self.sleep_list.borrow_mut().push(duration);
	}
}
