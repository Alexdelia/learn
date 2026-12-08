use crate::badge::badge;
use crate::item::{Item, parse_item};

fn item_of(head: &str, table: &str) -> Item {
	parse_item(&format!(
		"id = \"x\"\n{head}\n[name]\nofficial = \"X\"\n{table}"
	))
	.unwrap()
}

fn recognition(count: u16, not_recognized_by: &[&str]) -> String {
	let list = not_recognized_by
		.iter()
		.map(|name| format!("\"{name}\""))
		.collect::<Vec<_>>()
		.join(", ");
	format!(
		"[recognition]\nnot_recognized_by = [{list}]\n[recognition.count]\nvalue = {count}\nyear = 2024\nsource = \"https://s\"\n"
	)
}

fn badge_of(head: &str, table: &str) -> String {
	badge(&item_of(head, table))
}

#[test]
fn member_recognized_by_all() {
	assert_eq!(
		badge_of("kind = \"country\"\nun = \"member\"", ""),
		"UN member"
	);
}

#[test]
fn member_with_empty_not_recognized_list() {
	assert_eq!(
		badge_of(
			"kind = \"country\"\nun = \"member\"",
			&recognition(193, &[])
		),
		"UN member"
	);
}

#[test]
fn member_not_recognized_by_named_states() {
	assert_eq!(
		badge_of(
			"kind = \"country\"\nun = \"member\"",
			&recognition(192, &["Turkey"])
		),
		"UN member, not recognized by Turkey"
	);
	assert_eq!(
		badge_of(
			"kind = \"country\"\nun = \"member\"",
			&recognition(190, &["A", "B", "C"])
		),
		"UN member, not recognized by A, B, C"
	);
}

#[test]
fn member_not_recognized_by_count_above_three() {
	let names: Vec<String> = (0_u8..28_u8).map(|number| format!("S{number}")).collect();
	let refs: Vec<&str> = names.iter().map(String::as_str).collect();

	assert_eq!(
		badge_of(
			"kind = \"country\"\nun = \"member\"",
			&recognition(165, &refs)
		),
		"UN member, not recognized by 28"
	);
	assert_eq!(
		badge_of(
			"kind = \"country\"\nun = \"member\"",
			&recognition(189, &["A", "B", "C", "D"])
		),
		"UN member, not recognized by 4"
	);
}

#[test]
fn non_member_with_recognition() {
	assert_eq!(
		badge_of("kind = \"country\"", &recognition(113, &[])),
		"recognized by 113/193 UN members"
	);
}

#[test]
fn non_member_without_recognition() {
	assert_eq!(badge_of("kind = \"country\"", ""), "not a UN member");
}

#[test]
fn observer() {
	assert_eq!(
		badge_of("kind = \"country\"\nun = \"observer\"", ""),
		"UN observer"
	);
}

#[test]
fn territory_of_controller() {
	assert_eq!(
		badge_of("kind = \"territory\"\ncontroller = \"Denmark\"", ""),
		"territory of Denmark"
	);
}

#[test]
fn territory_without_controller() {
	assert_eq!(badge_of("kind = \"territory\"", ""), "territory");
}

#[test]
fn movement_with_hosts() {
	assert_eq!(
		badge_of(
			"kind = \"movement\"\nhost = [\"Turkey\", \"Iraq\", \"Iran\", \"Syria\"]",
			""
		),
		"movement: Turkey, Iraq, Iran, Syria"
	);
}

#[test]
fn movement_without_host() {
	assert_eq!(badge_of("kind = \"movement\"", ""), "movement");
}
