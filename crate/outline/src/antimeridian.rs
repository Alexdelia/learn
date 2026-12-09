use crate::bound::Bound;
use core::ops::Add as _;

const HALF_TURN: f64 = 180.0_f64;
const FULL_TURN: f64 = 360.0_f64;

pub(crate) fn contiguous_longitude(ring_list: &[Vec<(f64, f64)>]) -> Vec<Vec<(f64, f64)>> {
	let shifted = ring_list
		.iter()
		.map(|ring| ring.iter().map(|&point| shift_east(point)).collect())
		.collect::<Vec<_>>();
	let shifted_span = longitude_span(&shifted);
	if shifted_span < longitude_span(ring_list) && shifted_span <= HALF_TURN {
		shifted
	} else {
		ring_list.to_vec()
	}
}

fn longitude_span(ring_list: &[Vec<(f64, f64)>]) -> f64 {
	Bound::of(ring_list).map_or(0.0_f64, Bound::width)
}

fn shift_east((longitude, latitude): (f64, f64)) -> (f64, f64) {
	if longitude < 0.0_f64 {
		(longitude.add(FULL_TURN), latitude)
	} else {
		(longitude, latitude)
	}
}
