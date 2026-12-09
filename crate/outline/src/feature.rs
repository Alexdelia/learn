#[derive(Clone, Debug, PartialEq)]
pub struct Feature {
	pub alpha_3: String,
	pub name: String,
	pub polygon_list: Vec<Vec<(f64, f64)>>,
}
