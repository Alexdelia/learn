use crate::bound::Bound;
use core::ops::{Div as _, Mul as _, Sub as _};

const SIZE: f64 = 200.0_f64;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Fitted {
	pub height: f64,
	pub ring_list: Vec<Vec<(f64, f64)>>,
	pub width: f64,
}

pub(crate) fn fit(ring_list: &[Vec<(f64, f64)>]) -> Fitted {
	Bound::of(ring_list).map_or_else(
		|| Fitted {
			height: 0.0_f64,
			ring_list: Vec::new(),
			width: 0.0_f64,
		},
		|bound| scale_into(ring_list, bound),
	)
}

fn scale_into(ring_list: &[Vec<(f64, f64)>], bound: Bound) -> Fitted {
	let scale = SIZE.div(bound.width().max(bound.height()).max(f64::MIN_POSITIVE));
	let (min_x, min_y) = bound.min;
	Fitted {
		height: bound.height().mul(scale),
		ring_list: ring_list
			.iter()
			.map(|ring| {
				ring.iter()
					.map(|&(x, y)| (x.sub(min_x).mul(scale), y.sub(min_y).mul(scale)))
					.collect()
			})
			.collect(),
		width: bound.width().mul(scale),
	}
}
