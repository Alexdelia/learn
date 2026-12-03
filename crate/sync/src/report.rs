const UPLOAD_LINE: &str =
	"note type changed: one-way upload done; sync Anki desktop and AnkiDroid and choose Download\n";

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Report {
	pub created: Vec<String>,
	pub emptied: Vec<(String, u8)>,
	pub note_type_uploaded: bool,
	pub pulled: Vec<String>,
	pub pushed: Vec<String>,
	pub recreated: Vec<String>,
	pub unknown: Vec<String>,
}

#[must_use]
pub fn render_report(report: &Report) -> String {
	let text: String = report
		.note_type_uploaded
		.then(|| UPLOAD_LINE.to_owned())
		.into_iter()
		.chain(group_line_list(report))
		.collect();
	if text.is_empty() {
		"nothing to do\n".to_owned()
	} else {
		text
	}
}

fn group_line_list(report: &Report) -> impl Iterator<Item = String> {
	[
		("created", &report.created),
		("pushed", &report.pushed),
		("pulled", &report.pulled),
		("recreated", &report.recreated),
		("unknown", &report.unknown),
	]
	.into_iter()
	.flat_map(|(label, id_list)| id_list.iter().map(move |id| format!("{label} {id}\n")))
	.chain(
		report
			.emptied
			.iter()
			.map(|emptied| emptied_line(&emptied.0, emptied.1)),
	)
}

fn emptied_line(id: &str, slot: u8) -> String {
	format!(
		"{id} picture {slot} removed: in Anki desktop run Tools > Empty Cards before giving slot {slot} a new subject\n"
	)
}
