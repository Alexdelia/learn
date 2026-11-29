#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Report {
	pub created: Vec<String>,
	pub pulled: Vec<String>,
	pub pushed: Vec<String>,
	pub recreated: Vec<String>,
	pub unknown: Vec<String>,
}

#[must_use]
pub fn render_report(report: &Report) -> String {
	let text: String = [
		("created", &report.created),
		("pushed", &report.pushed),
		("pulled", &report.pulled),
		("recreated", &report.recreated),
		("unknown", &report.unknown),
	]
	.into_iter()
	.flat_map(|(label, id_list)| id_list.iter().map(move |id| format!("{label} {id}\n")))
	.collect();
	if text.is_empty() {
		"nothing to do\n".to_owned()
	} else {
		text
	}
}
