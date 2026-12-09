use crate::antimeridian::contiguous_longitude;
use crate::bound::Bound;

const FIJI_EAST: [(f64, f64); 4] = [
	(177.0, -17.0),
	(179.9, -17.0),
	(178.0, -18.0),
	(177.0, -17.0),
];
const FIJI_WEST: [(f64, f64); 4] = [
	(-180.0, -16.0),
	(-179.0, -16.0),
	(-179.0, -17.0),
	(-180.0, -16.0),
];
const CROSSING: [(f64, f64); 3] = [(179.0, 0.0), (-179.0, 0.0), (-179.0, 1.0)];
const CROSSING_SHIFTED: [(f64, f64); 3] = [(179.0, 0.0), (181.0, 0.0), (181.0, 1.0)];
const EUROPE: [(f64, f64); 3] = [(-10.0, 40.0), (5.0, 40.0), (5.0, 50.0)];
const ANTARCTICA: [(f64, f64); 9] = [
	(-180.0, -80.0),
	(-90.0, -75.0),
	(-0.1, -70.0),
	(0.0, -70.0),
	(90.0, -75.0),
	(180.0, -80.0),
	(180.0, -90.0),
	(-180.0, -90.0),
	(-180.0, -80.0),
];
const MAX_FIJI_WIDTH: f64 = 10.0;

#[test]
fn antimeridian_not_stretched() {
	let bound = Bound::of(&contiguous_longitude(&[
		FIJI_EAST.to_vec(),
		FIJI_WEST.to_vec(),
	]))
	.unwrap();

	assert!(bound.width() < MAX_FIJI_WIDTH, "width {}", bound.width());
}

#[test]
fn crossing_shape_moves_west_longitude_east() {
	assert_eq!(
		contiguous_longitude(&[CROSSING.to_vec()]),
		[CROSSING_SHIFTED.to_vec()]
	);
}

#[test]
fn shape_off_antimeridian_unchanged() {
	assert_eq!(contiguous_longitude(&[EUROPE.to_vec()]), [EUROPE.to_vec()]);
}

#[test]
fn antarctica_not_shifted() {
	assert_eq!(
		contiguous_longitude(&[ANTARCTICA.to_vec()]),
		[ANTARCTICA.to_vec()]
	);
}
