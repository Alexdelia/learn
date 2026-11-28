use crate::clock::{Clock as _, SystemClock};

#[test]
fn system_clock_is_after_2026() {
	assert!(SystemClock.now().year() >= 2026);
}
