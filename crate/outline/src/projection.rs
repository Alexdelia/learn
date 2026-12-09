use crate::bound::Bound;
use core::ops::{Mul as _, Sub as _};

pub(crate) fn project(ring_list: &[Vec<(f64, f64)>]) -> Vec<Vec<(f64, f64)>> {
	Bound::of(ring_list).map_or_else(Vec::new, |bound| {
		let (centre_longitude, centre_latitude) = bound.centre();
		let horizontal_scale = centre_latitude.to_radians().cos();
		ring_list
			.iter()
			.map(|ring| {
				ring.iter()
					.map(|&(longitude, latitude)| {
						(
							longitude.sub(centre_longitude).mul(horizontal_scale),
							centre_latitude.sub(latitude),
						)
					})
					.collect()
			})
			.collect()
	})
}
