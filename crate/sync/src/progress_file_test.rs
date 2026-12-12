extern crate alloc;

use alloc::collections::BTreeMap;

use anki::Flag;
use chemistry::Chemistry;
use jiff::civil::{Date, date};
use subject::Subject as _;

use crate::error::Error;
use crate::progress::CardProgress;
use crate::progress_file::{
	read_flag as read_flag_of, read_mastered as read_mastered_of,
	write_progress as write_progress_of,
};

fn read_flag(text: Option<&str>) -> Result<BTreeMap<String, Flag>, Error> {
	read_flag_of(text, Chemistry.card_list())
}

fn read_mastered(text: Option<&str>) -> Result<Option<Date>, Error> {
	read_mastered_of(text, Chemistry.card_list())
}

fn write_progress(
	text: Option<&str>,
	card: &BTreeMap<&'static str, CardProgress>,
	mastered: Option<Date>,
) -> Result<String, Error> {
	write_progress_of(text, card, mastered, Chemistry.card_list())
}

fn seen() -> CardProgress {
	CardProgress {
		first_mature: Some(date(2027, 1, 10)),
		first_seen: Some(date(2026, 11, 29)),
		flag: None,
		lapses: 1,
		mature: true,
		reviews: 7,
	}
}

fn unseen() -> CardProgress {
	CardProgress {
		first_mature: None,
		first_seen: None,
		flag: None,
		lapses: 0,
		mature: false,
		reviews: 0,
	}
}

#[test]
fn write_sets_mastered() {
	let card = BTreeMap::from([("fact", seen())]);

	let text = write_progress(None, &card, Some(date(2026, 11, 28))).unwrap();

	assert_eq!(
		text,
		"mastered = 2026-11-28\n\n[fact]\nfirst_seen = 2026-11-29\nfirst_mature = 2027-01-10\nmature = true\nreviews = 7\nlapses = 1\n"
	);
}

#[test]
fn write_keeps_mastered() {
	let before = "mastered = 2026-11-28\n\n[fact]\nmature = false\n";
	let card = BTreeMap::from([("fact", seen())]);

	let text = write_progress(Some(before), &card, Some(date(2026, 11, 28))).unwrap();

	assert!(text.starts_with("mastered = 2026-11-28\n"));
	assert_eq!(
		read_mastered(Some(&text)).unwrap(),
		Some(date(2026, 11, 28))
	);
}

#[test]
fn write_removes_mastered_when_none() {
	let before = "mastered = 2026-11-28\n";

	let text = write_progress(Some(before), &BTreeMap::new(), None).unwrap();

	assert_eq!(read_mastered(Some(&text)).unwrap(), None);
}

#[test]
fn write_is_stable() {
	let card = BTreeMap::from([("fact", seen()), ("picture_1", unseen()), ("table", seen())]);
	let first = write_progress(None, &card, Some(date(2026, 11, 28))).unwrap();

	let second = write_progress(Some(&first), &card, Some(date(2026, 11, 28))).unwrap();

	assert_eq!(second, first);
	assert!(first.contains("\n\n[picture_1]\nmature = false\nreviews = 0\nlapses = 0\n"));
}

#[test]
fn write_updates_a_card_table_in_place() {
	let card = BTreeMap::from([("fact", seen())]);
	let first = write_progress(None, &BTreeMap::from([("fact", unseen())]), None).unwrap();

	let second = write_progress(Some(&first), &card, None).unwrap();

	assert!(second.contains("first_seen = 2026-11-29"));
	assert!(second.contains("reviews = 7"));
}

#[test]
fn write_rejects_unparsable_text() {
	let error = write_progress(Some("mastered = ["), &BTreeMap::new(), None).unwrap_err();

	assert!(error.to_string().starts_with("progress.toml: "));
}

#[test]
fn write_rejects_date_outside_toml_range() {
	let card = BTreeMap::from([("fact", seen())]);

	assert!(
		write_progress(None, &card, Some(date(-1, 1, 1)))
			.unwrap_err()
			.to_string()
			.starts_with("progress.toml: ")
	);
	let early = CardProgress {
		first_seen: Some(date(-1, 1, 1)),
		..seen()
	};
	assert!(
		write_progress(None, &BTreeMap::from([("fact", early)]), None)
			.unwrap_err()
			.to_string()
			.starts_with("progress.toml: ")
	);
}

#[test]
fn read_absent_text_is_none() {
	assert_eq!(read_mastered(None).unwrap(), None);
}

#[test]
fn read_without_key_is_none() {
	assert_eq!(read_mastered(Some("[fact]\nreviews = 1\n")).unwrap(), None);
}

#[test]
fn read_date() {
	assert_eq!(
		read_mastered(Some("mastered = 2026-11-28\n")).unwrap(),
		Some(date(2026, 11, 28))
	);
}

#[test]
fn read_rejects_non_date() {
	for text in [
		"mastered = \"yesterday\"\n",
		"mastered = 2026-11-28T10:00:00\n",
		"mastered = [",
	] {
		let error = read_mastered(Some(text)).unwrap_err();
		assert!(error.to_string().starts_with("progress.toml: "), "{text}");
	}
}

#[test]
fn write_rejects_non_date_mastered_in_text() {
	let error = write_progress(Some("mastered = 1\n"), &BTreeMap::new(), None).unwrap_err();

	assert!(error.to_string().starts_with("progress.toml: "));
}

#[test]
fn write_rejects_first_mature_outside_toml_range() {
	let early = CardProgress {
		first_mature: Some(date(-1, 1, 1)),
		..seen()
	};

	let error = write_progress(None, &BTreeMap::from([("fact", early)]), None).unwrap_err();

	assert!(error.to_string().starts_with("progress.toml: "));
}

#[test]
fn mastered_inside_card_table_is_rejected() {
	let text = "[symbol]\nmature = false\nmastered = 2026-12-01\n";

	for error in [
		read_mastered(Some(text)).unwrap_err(),
		write_progress(Some(text), &BTreeMap::new(), None).unwrap_err(),
	] {
		assert_eq!(
			error.to_string(),
			"progress.toml: mastered must be above the first [table]"
		);
	}
}

#[test]
fn flag_above_first_table_is_rejected() {
	let text = "flag = \"red\"\n\n[fact]\nmature = false\n";

	for error in [
		read_flag(Some(text)).unwrap_err(),
		read_mastered(Some(text)).unwrap_err(),
		write_progress(Some(text), &BTreeMap::new(), None).unwrap_err(),
	] {
		assert_eq!(
			error.to_string(),
			"progress.toml: flag belongs in a card table, not above the first [table]"
		);
	}
}

#[test]
fn unknown_key_inside_card_table_is_rejected() {
	let error = read_mastered(Some("[table]\nnote = 1\n")).unwrap_err();

	assert_eq!(
		error.to_string(),
		"progress.toml: note is not a progress key"
	);
}

#[test]
fn known_keys_inside_card_table_are_accepted() {
	let text = "[fact]\nfirst_seen = 2026-11-29\nfirst_mature = 2027-01-10\nmature = true\nreviews = 7\nlapses = 1\n";

	assert_eq!(read_mastered(Some(text)).unwrap(), None);
}

#[test]
fn write_drops_table_of_absent_card() {
	let before = "mastered = 2026-11-28\n\n[fact]\nmature = false\n\n[picture_2]\nmature = true\nreviews = 9\nlapses = 0\n\n[notes]\nkept = true\n";
	let card = BTreeMap::from([("fact", unseen())]);

	let text = write_progress(Some(before), &card, Some(date(2026, 11, 28))).unwrap();

	assert_eq!(
		text,
		"mastered = 2026-11-28\n\n[fact]\nmature = false\nreviews = 0\nlapses = 0\n\n[notes]\nkept = true\n"
	);
}

#[test]
fn write_puts_flag_first_in_card_table() {
	let card = BTreeMap::from([(
		"outline_name",
		CardProgress {
			flag: Some(Flag::Red),
			..unseen()
		},
	)]);

	let text = write_progress(None, &card, None).unwrap();

	assert_eq!(
		text,
		"[outline_name]\nflag = \"red\"\nmature = false\nreviews = 0\nlapses = 0\n"
	);
}

#[test]
fn write_without_flag_has_no_flag_key() {
	let card = BTreeMap::from([("fact", seen())]);

	let text = write_progress(None, &card, None).unwrap();

	assert!(!text.contains("flag"));
}

#[test]
fn write_keeps_existing_flag_key_accepted() {
	let before = "[fact]\nflag = \"red\"\nmature = false\n";
	let card = BTreeMap::from([("fact", unseen())]);

	let text = write_progress(Some(before), &card, None).unwrap();

	assert!(!text.contains("flag"));
	assert_eq!(read_mastered(Some(before)).unwrap(), None);
}

#[test]
fn read_flag_lists_flagged_cards() {
	let text = "[fact]\nflag = \"red\"\nmature = false\n\n[name]\nmature = false\n\n[table]\nflag = \"turquoise\"\n";

	assert_eq!(
		read_flag(Some(text)).unwrap(),
		BTreeMap::from([
			("fact".to_owned(), Flag::Red),
			("table".to_owned(), Flag::Turquoise),
		])
	);
}

#[test]
fn read_flag_of_missing_text_is_empty() {
	assert_eq!(read_flag(None).unwrap(), BTreeMap::new());
}

#[test]
fn unknown_flag_color_is_error() {
	let error = read_flag(Some("[fact]\nflag = \"crimson\"\n")).unwrap_err();

	assert_eq!(
		error.to_string(),
		"progress.toml: flag \"crimson\" in [fact] is not a flag color"
	);
}

#[test]
fn flag_not_a_string_is_error() {
	let error = read_flag(Some("[symbol]\nflag = 1\n")).unwrap_err();

	assert_eq!(
		error.to_string(),
		"progress.toml: flag in [symbol] is not a string"
	);
}

#[test]
fn read_flag_rejects_unparsable_text() {
	for text in ["[fact", "[fact]\nnote = 1\n"] {
		let error = read_flag(Some(text)).unwrap_err();
		assert!(error.to_string().starts_with("progress.toml: "), "{text}");
	}
}
