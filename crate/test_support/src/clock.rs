use clock::Clock;
use jiff::Zoned;

#[derive(Clone, Debug)]
pub struct FakeClock {
	zoned: Zoned,
}

impl FakeClock {
	#[must_use]
	pub const fn at(zoned: Zoned) -> Self {
		Self { zoned }
	}
}

impl Clock for FakeClock {
	fn now(&self) -> Zoned {
		self.zoned.clone()
	}
}
