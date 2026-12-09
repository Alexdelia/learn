use crate::bound::Bound;

const RING_A: [(f64, f64); 2] = [(1.0, 5.0), (3.0, 2.0)];
const RING_B: [(f64, f64); 1] = [(-2.0, 4.0)];
const SAMPLE: Bound = Bound {
	max: (4.0_f64, 3.0_f64),
	min: (-2.0_f64, 1.0_f64),
};

#[test]
fn spans_every_ring() {
	let bound = Bound::of(&[RING_A.to_vec(), RING_B.to_vec()]).unwrap();

	assert_eq!(
		bound,
		Bound {
			max: (3.0_f64, 5.0_f64),
			min: (-2.0_f64, 2.0_f64),
		}
	);
}

#[test]
fn measures_width_and_height() {
	assert_eq!((SAMPLE.width(), SAMPLE.height()), (6.0_f64, 2.0_f64));
}

#[test]
fn centre_is_middle() {
	assert_eq!(SAMPLE.centre(), (1.0_f64, 2.0_f64));
}

#[test]
fn no_point_has_no_bound() {
	assert_eq!(Bound::of(&[Vec::new()]), None);
}
