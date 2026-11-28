use jiff::Zoned;

pub trait Clock {
	fn now(&self) -> Zoned;
}

#[derive(Clone, Copy, Debug)]
pub struct SystemClock;

impl Clock for SystemClock {
	fn now(&self) -> Zoned {
		Zoned::now()
	}
}
