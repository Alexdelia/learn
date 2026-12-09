use crate::fit::{Fitted, fit};

const WIDE: [(f64, f64); 3] = [(-2.0, -1.0), (2.0, -1.0), (2.0, 1.0)];
const WIDE_FITTED: [(f64, f64); 3] = [(0.0, 0.0), (200.0, 0.0), (200.0, 100.0)];
const TALL: [(f64, f64); 2] = [(5.0, 0.0), (6.0, 4.0)];

#[test]
fn wide_shape_spans_full_width() {
	assert_eq!(
		fit(&[WIDE.to_vec()]),
		Fitted {
			height: 100.0,
			ring_list: vec![WIDE_FITTED.to_vec()],
			width: 200.0,
		}
	);
}

#[test]
fn tall_shape_spans_full_height() {
	let fitted = fit(&[TALL.to_vec()]);

	assert_eq!((fitted.width, fitted.height), (50.0_f64, 200.0_f64));
}

#[test]
fn empty_shape_has_no_size() {
	assert_eq!(
		fit(&[]),
		Fitted {
			height: 0.0,
			ring_list: Vec::new(),
			width: 0.0,
		}
	);
}
