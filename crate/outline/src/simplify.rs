use core::ops::{Div as _, Mul as _, Sub as _};

const PIXEL_TOLERANCE: f64 = 0.5_f64;
const CLOSED_TRIANGLE_LENGTH: usize = 4;

#[derive(Clone, Copy, Debug)]
struct Split<'interior> {
	after: &'interior [(f64, f64)],
	before: &'interior [(f64, f64)],
	pivot: (f64, f64),
}

pub(crate) fn simplify(ring_list: &[Vec<(f64, f64)>]) -> Vec<Vec<(f64, f64)>> {
	ring_list
		.iter()
		.map(|ring| simplify_ring(ring))
		.filter(|ring| ring.len() >= CLOSED_TRIANGLE_LENGTH)
		.collect()
}

fn simplify_ring(ring: &[(f64, f64)]) -> Vec<(f64, f64)> {
	ring.split_first()
		.and_then(|(first, rest)| {
			rest.split_last()
				.map(|(last, interior)| (first, interior, last))
		})
		.map_or_else(Vec::new, |(&first, interior, &last)| {
			let mut kept = vec![first];
			keep_far_point(first, interior, last, &mut kept);
			kept.push(last);
			kept
		})
}

fn keep_far_point(
	start: (f64, f64),
	interior: &[(f64, f64)],
	end: (f64, f64),
	kept: &mut Vec<(f64, f64)>,
) {
	if let Some(split) = split_at_farthest(start, interior, end) {
		keep_far_point(start, split.before, split.pivot, kept);
		kept.push(split.pivot);
		keep_far_point(split.pivot, split.after, end, kept);
	}
}

fn split_at_farthest(
	start: (f64, f64),
	interior: &[(f64, f64)],
	end: (f64, f64),
) -> Option<Split<'_>> {
	interior
		.iter()
		.enumerate()
		.map(|(index, &point)| (index, point, segment_distance(point, start, end)))
		.max_by(|left, right| left.2.total_cmp(&right.2))
		.filter(|&(_, _, distance)| distance > PIXEL_TOLERANCE)
		.map(|(index, pivot, _)| split_at_pivot(interior, index, pivot))
}

fn split_at_pivot(interior: &[(f64, f64)], index: usize, pivot: (f64, f64)) -> Split<'_> {
	let (before, from_pivot) = interior.split_at(index);
	Split {
		after: from_pivot.get(1..).unwrap_or_default(),
		before,
		pivot,
	}
}

fn segment_distance(point: (f64, f64), start: (f64, f64), end: (f64, f64)) -> f64 {
	let (delta_x, delta_y) = (end.0.sub(start.0), end.1.sub(start.1));
	let (offset_x, offset_y) = (point.0.sub(start.0), point.1.sub(start.1));
	let length_square = delta_x.mul_add(delta_x, delta_y.mul(delta_y));
	let along = if length_square > 0.0_f64 {
		offset_x
			.mul_add(delta_x, offset_y.mul(delta_y))
			.div(length_square)
			.clamp(0.0_f64, 1.0_f64)
	} else {
		0.0_f64
	};
	offset_x
		.sub(along.mul(delta_x))
		.hypot(offset_y.sub(along.mul(delta_y)))
}
