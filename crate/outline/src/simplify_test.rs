use crate::simplify::simplify;

const NEAR_CORNER: [(f64, f64); 7] = [
	(0.0, 0.0),
	(50.0, 0.2),
	(100.0, 0.0),
	(100.3, 0.1),
	(100.0, 100.0),
	(0.0, 100.0),
	(0.0, 0.0),
];
const NEAR_CORNER_SIMPLIFIED: [(f64, f64); 5] = [
	(0.0, 0.0),
	(100.3, 0.1),
	(100.0, 100.0),
	(0.0, 100.0),
	(0.0, 0.0),
];
const NOTCH: [(f64, f64); 7] = [
	(0.0, 0.0),
	(10.0, 0.0),
	(10.0, 1.0),
	(11.0, 1.0),
	(11.0, 10.0),
	(0.0, 10.0),
	(0.0, 0.0),
];
const SPECK: [(f64, f64); 4] = [(5.0, 5.0), (5.2, 5.0), (5.2, 5.2), (5.0, 5.0)];
const SQUARE: [(f64, f64); 5] = [(0.0, 0.0), (9.0, 0.0), (9.0, 9.0), (0.0, 9.0), (0.0, 0.0)];
const LONE_POINT: [(f64, f64); 1] = [(1.0, 1.0)];

#[test]
fn drops_close_points() {
	assert_eq!(
		simplify(&[NEAR_CORNER.to_vec()]),
		[NEAR_CORNER_SIMPLIFIED.to_vec()]
	);
}

#[test]
fn keeps_corners() {
	assert_eq!(simplify(&[NOTCH.to_vec()]), [NOTCH.to_vec()]);
}

#[test]
fn drops_ring_smaller_than_a_pixel() {
	assert_eq!(
		simplify(&[SPECK.to_vec(), SQUARE.to_vec()]),
		[SQUARE.to_vec()]
	);
}

#[test]
fn drops_ring_without_two_points() {
	assert_eq!(
		simplify(&[Vec::new(), LONE_POINT.to_vec()]),
		Vec::<Vec<(f64, f64)>>::new()
	);
}
