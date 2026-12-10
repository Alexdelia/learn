use core::time::Duration;

pub trait Sleep {
	fn sleep(&self, duration: Duration);
}
