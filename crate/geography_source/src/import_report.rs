#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ImportReport {
	pub ambiguous: Vec<(String, String)>,
	pub created: Vec<String>,
	pub flag_failed: Vec<(String, String)>,
	pub flag_missing: Vec<String>,
	pub outline_missing: Vec<String>,
	pub refreshed: Vec<String>,
}
