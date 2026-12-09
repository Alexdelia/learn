use core::ops::Mul as _;

use crate::fit::Fitted;

const LONGER_TO_SHORTER_MAX: f64 = 10.0_f64;

pub(crate) fn is_drawable(fitted: &Fitted) -> bool {
	let shorter = fitted.width.min(fitted.height);
	let longer = fitted.width.max(fitted.height);
	!fitted.ring_list.is_empty() && shorter.mul(LONGER_TO_SHORTER_MAX) >= longer
}
