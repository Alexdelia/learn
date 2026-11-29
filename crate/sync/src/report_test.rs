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
