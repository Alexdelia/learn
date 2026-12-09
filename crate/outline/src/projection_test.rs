use crate::bound::Bound;
use crate::projection::project;
use core::ops::Sub as _;

const EPSILON: f64 = 1e-9_f64;
const EQUATOR_SQUARE: [(f64, f64); 4] = [(10.0, -0.5), (11.0, -0.5), (11.0, 0.5), (10.0, 0.5)];
const SIXTY_NORTH_WIDE: [(f64, f64); 4] = [(10.0, 59.5), (12.0, 59.5), (12.0, 60.5), (10.0, 60.5)];
const MERIDIAN: [(f64, f64); 2] = [(0.0, 0.0), (0.0, 1.0)];

fn projected_size(ring: &[(f64, f64)]) -> (f64, f64) {
	let bound = Bound::of(&project(&[ring.to_vec()])).unwrap();
	(bound.width(), bound.height())
}

fn assert_close(actual: f64, expected: f64) {
	assert!(
		actual.sub(expected).abs() < EPSILON,
		"{actual} != {expected}"
	);
}

#[test]
fn square_degree_at_equator_is_square() {
	let (width, height) = projected_size(&EQUATOR_SQUARE);

	assert_close(width, height);
}

#[test]
fn wider_than_tall_at_sixty_degrees_halved() {
	let (width, height) = projected_size(&SIXTY_NORTH_WIDE);

	assert_close(width, 1.0_f64);
	assert_close(height, 1.0_f64);
}

#[test]
fn north_is_up() {
	let projected = project(&[MERIDIAN.to_vec()]);

	assert!(projected[0][1].1 < projected[0][0].1);
}

#[test]
fn empty_shape_stays_empty() {
	assert_eq!(project(&[]), Vec::<Vec<(f64, f64)>>::new());
}
