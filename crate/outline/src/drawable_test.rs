use crate::drawable::is_drawable;
use crate::feature::Feature;
use crate::fitted_outline::fitted_outline;

fn rectangle_drawable(width: f64, height: f64) -> bool {
	is_drawable(&fitted_outline(&Feature {
		alpha_3: "AAA".to_owned(),
		name: "Shape".to_owned(),
		polygon_list: vec![vec![
			(0.0_f64, 0.0_f64),
			(width, 0.0_f64),
			(width, height),
			(0.0_f64, height),
			(0.0_f64, 0.0_f64),
		]],
	}))
}

#[test]
fn square_is_drawable() {
	assert!(rectangle_drawable(10.0_f64, 10.0_f64));
}

#[test]
fn shorter_side_just_over_a_tenth_is_drawable() {
	assert!(rectangle_drawable(10.0_f64, 1.05_f64));
}

#[test]
fn shorter_side_just_under_a_tenth_is_not_drawable() {
	assert!(!rectangle_drawable(10.0_f64, 0.95_f64));
}

#[test]
fn empty_shape_is_not_drawable() {
	assert!(!is_drawable(&fitted_outline(&Feature {
		alpha_3: "AAA".to_owned(),
		name: "Shape".to_owned(),
		polygon_list: Vec::new(),
	})));
}
