use core::time::Duration;

use crate::sleep::Sleep as _;
use crate::system_sleep::SystemSleep;

#[test]
fn zero_duration_returns() {
	SystemSleep.sleep(Duration::ZERO);
}
