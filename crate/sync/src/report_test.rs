use crate::report::{Report, render_report};

fn id_list(list: &[&str]) -> Vec<String> {
	list.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn renders_each_group() {
	let report = Report {
		created: id_list(&["iron"]),
		pulled: id_list(&["gold", "neon"]),
		pushed: id_list(&["argon"]),
		recreated: id_list(&["tin"]),
		unknown: id_list(&["mystery"]),
		emptied: Vec::new(),
		note_type_uploaded: false,
	};

	assert_eq!(
		render_report(&report),
		"created iron\npushed argon\npulled gold\npulled neon\nrecreated tin\nunknown mystery\n"
	);
}

#[test]
fn empty_report_says_nothing_to_do() {
	assert_eq!(render_report(&Report::default()), "nothing to do\n");
}

#[test]
fn emptied_picture_line() {
	let report = Report {
		unknown: id_list(&["mystery"]),
		emptied: vec![("iron".to_owned(), 2), ("gold".to_owned(), 6)],
		..Report::default()
	};

	assert_eq!(
		render_report(&report),
		"unknown mystery\n\
		iron picture 2 removed: in Anki desktop run Tools > Empty Cards before giving slot 2 a new subject\n\
		gold picture 6 removed: in Anki desktop run Tools > Empty Cards before giving slot 6 a new subject\n"
	);
}

#[test]
fn render_report_names_upload() {
	let report = Report {
		created: id_list(&["iron"]),
		note_type_uploaded: true,
		..Report::default()
	};

	assert_eq!(
		render_report(&report),
		"note type changed: one-way upload done; sync Anki desktop and AnkiDroid and choose Download\ncreated iron\n"
	);
}

#[test]
fn upload_alone_is_not_nothing_to_do() {
	let report = Report {
		note_type_uploaded: true,
		..Report::default()
	};

	assert_eq!(
		render_report(&report),
		"note type changed: one-way upload done; sync Anki desktop and AnkiDroid and choose Download\n"
	);
}
