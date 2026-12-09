use crate::conflict::Conflict;
use crate::government::Government;
use crate::host_share::HostShare;
use crate::movement_text;
use crate::referendum::Referendum;
use crate::share::Share;

fn referendum(recognized: bool) -> Referendum {
	Referendum {
		date: "2017-10-01".to_owned(),
		question: "Independence?".to_owned(),
		recognized,
		source: "https://s".to_owned(),
		turnout: Share::from_tenth(430),
		yes: Share::from_tenth(920),
	}
}

fn conflict(end: Option<&str>, outcome: &str) -> Conflict {
	Conflict {
		end: end.map(str::to_owned),
		outcome: outcome.to_owned(),
		side_list: vec!["PKK".to_owned(), "Turkey".to_owned()],
		source: "https://s".to_owned(),
		start: "1984".to_owned(),
	}
}

fn government(control_list: &[&str]) -> Government {
	Government {
		control_list: control_list.iter().map(|&city| city.to_owned()).collect(),
		name: "Kurdistan Regional Government".to_owned(),
		since: "1992".to_owned(),
		source: "https://s".to_owned(),
	}
}

#[test]
fn referendum_line() {
	assert_eq!(
		movement_text::referendum_line(&referendum(false)),
		"2017-10-01: 92.0% yes, turnout 43.0%, not recognized by host"
	);
}

#[test]
fn recognized_referendum_line() {
	assert_eq!(
		movement_text::referendum_line(&referendum(true)),
		"2017-10-01: 92.0% yes, turnout 43.0%, recognized by host"
	);
}

#[test]
fn conflict_with_end() {
	assert_eq!(
		movement_text::conflict_line(&conflict(Some("2015"), "ceasefire")),
		"1984 to 2015: PKK vs Turkey, ceasefire"
	);
}

#[test]
fn conflict_ongoing_when_no_end() {
	assert_eq!(
		movement_text::conflict_line(&conflict(None, "insurgency")),
		"since 1984, ongoing: PKK vs Turkey, insurgency"
	);
}

#[test]
fn host_share_names_host_then_shares() {
	let share = HostShare {
		area: Share::from_tenth(63),
		host: "Spain".to_owned(),
		population: Share::from_tenth(164),
		source: "https://s".to_owned(),
		year: 2024,
	};

	assert_eq!(
		movement_text::host_share_line(&share),
		"Spain: 16.4% of population, 6.3% of area (2024)"
	);
}

#[test]
fn government_names_its_control() {
	assert_eq!(
		movement_text::government_line_list(&government(&["Erbil", "Duhok"])),
		[
			"Kurdistan Regional Government since 1992",
			"controls Erbil, Duhok",
		]
	);
}

#[test]
fn government_without_control_is_one_line() {
	assert_eq!(
		movement_text::government_line_list(&government(&[])),
		["Kurdistan Regional Government since 1992"]
	);
}
