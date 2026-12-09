use crate::bound::Bound;
use core::ops::{Add as _, Mul as _, Sub as _};
use core::slice;

const DOMINANT_SHARE: f64 = 0.5_f64;
const LARGE_SHARE_OF_LARGEST: f64 = 0.1_f64;
const SMALL_SHARE_OF_LARGEST: f64 = 0.01_f64;
const FULL_GROWTH: f64 = 1.0_f64;
const NEAR_GROWTH: f64 = 0.25_f64;
const HALF: f64 = 0.5_f64;

struct Largest {
	area: f64,
	full_reach: Option<Bound>,
	near_reach: Option<Bound>,
}

pub(crate) fn frame(ring_list: &[Vec<(f64, f64)>]) -> Vec<Vec<(f64, f64)>> {
	let area_list = ring_list.iter().map(|ring| area(ring)).collect::<Vec<_>>();
	let total_area = area_list.iter().sum::<f64>();
	match ring_list
		.iter()
		.zip(&area_list)
		.max_by(|left, right| left.1.total_cmp(right.1))
	{
		Some((largest, &largest_area)) if largest_area >= total_area.mul(DOMINANT_SHARE) => {
			keep_near(ring_list, &area_list, &largest_of(largest, largest_area))
		}
		_ => ring_list.to_vec(),
	}
}

fn largest_of(ring: &Vec<(f64, f64)>, area: f64) -> Largest {
	let bound = Bound::of(slice::from_ref(ring));
	Largest {
		area,
		full_reach: bound.map(|found| grown(found, FULL_GROWTH)),
		near_reach: bound.map(|found| grown(found, NEAR_GROWTH)),
	}
}

fn keep_near(
	ring_list: &[Vec<(f64, f64)>],
	area_list: &[f64],
	largest: &Largest,
) -> Vec<Vec<(f64, f64)>> {
	ring_list
		.iter()
		.zip(area_list)
		.filter(|&(ring, &ring_area)| is_kept(ring, ring_area, largest))
		.map(|(ring, _)| ring.clone())
		.collect()
}

fn is_kept(ring: &Vec<(f64, f64)>, ring_area: f64, largest: &Largest) -> bool {
	ring_area >= largest.area.mul(LARGE_SHARE_OF_LARGEST)
		|| (ring_area >= largest.area.mul(SMALL_SHARE_OF_LARGEST)
			&& within(ring, largest.full_reach))
		|| within(ring, largest.near_reach)
}

fn within(ring: &Vec<(f64, f64)>, reach: Option<Bound>) -> bool {
	Bound::of(slice::from_ref(ring))
		.zip(reach)
		.is_some_and(|(bound, outer)| {
			outer.min.0 <= bound.min.0
				&& outer.min.1 <= bound.min.1
				&& bound.max.0 <= outer.max.0
				&& bound.max.1 <= outer.max.1
		})
}

fn grown(bound: Bound, share: f64) -> Bound {
	let (width, height) = (bound.width().mul(share), bound.height().mul(share));
	Bound {
		max: (bound.max.0.add(width), bound.max.1.add(height)),
		min: (bound.min.0.sub(width), bound.min.1.sub(height)),
	}
}

fn area(ring: &[(f64, f64)]) -> f64 {
	ring.iter()
		.zip(ring.iter().skip(1))
		.map(|(&(x1, y1), &(x2, y2))| x1.mul(y2).sub(x2.mul(y1)))
		.sum::<f64>()
		.abs()
		.mul(HALF)
}
