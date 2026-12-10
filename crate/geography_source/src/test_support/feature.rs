use outline::Feature;

pub(crate) fn square_feature(alpha_3: &str) -> Feature {
	Feature {
		alpha_3: alpha_3.to_owned(),
		name: alpha_3.to_owned(),
		polygon_list: vec![vec![
			(0.0, 0.0),
			(1.0, 0.0),
			(1.0, 1.0),
			(0.0, 1.0),
			(0.0, 0.0),
		]],
	}
}
