extern crate alloc;

use alloc::collections::BTreeMap;

use jiff::civil::date;

use crate::progress::CardProgress;
use crate::progress_file::{read_mastered, write_progress};

fn seen() -> CardProgress {
	CardProgress {
		first_mature: Some(date(2027, 1, 10)),
		first_seen: Some(date(2026, 11, 29)),
		lapses: 1,
		mature: true,
		reviews: 7,
	}
}

fn unseen() -> CardProgress {
	CardProgress {
		first_mature: None,
		first_seen: None,
		lapses: 0,
		mature: false,
		reviews: 0,
	}
}

#[test]
fn write_sets_mastered() {
	let card = BTreeMap::from([("image", seen())]);

	let text = write_progress(None, &card, Some(date(2026, 11, 28))).unwrap();

	assert_eq!(
		text,
		"mastered = 2026-11-28\n\n[image]\nfirst_seen = 2026-11-29\nfirst_mature = 2027-01-10\nmature = true\nreviews = 7\nlapses = 1\n"
	);
}

#[test]
fn write_keeps_mastered() {
	let before = "mastered = 2026-11-28\n\n[image]\nmature = false\n";
	let card = BTreeMap::from([("image", seen())]);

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
	let card = BTreeMap::from([("image", seen()), ("name", unseen()), ("symbol", seen())]);
	let first = write_progress(None, &card, Some(date(2026, 11, 28))).unwrap();

	let second = write_progress(Some(&first), &card, Some(date(2026, 11, 28))).unwrap();

	assert_eq!(second, first);
	assert!(first.contains("\n\n[name]\nmature = false\nreviews = 0\nlapses = 0\n"));
}

#[test]
fn write_updates_a_card_table_in_place() {
	let card = BTreeMap::from([("image", seen())]);
	let first = write_progress(None, &BTreeMap::from([("image", unseen())]), None).unwrap();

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
	let card = BTreeMap::from([("image", seen())]);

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
		write_progress(None, &BTreeMap::from([("image", early)]), None)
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
	assert_eq!(read_mastered(Some("[image]\nreviews = 1\n")).unwrap(), None);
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

	let error = write_progress(None, &BTreeMap::from([("image", early)]), None).unwrap_err();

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
fn unknown_key_inside_card_table_is_rejected() {
	let error = read_mastered(Some("[name]\nnote = 1\n")).unwrap_err();

	assert_eq!(
		error.to_string(),
		"progress.toml: note is not a progress key"
	);
}

#[test]
fn known_keys_inside_card_table_are_accepted() {
	let text = "[image]\nfirst_seen = 2026-11-29\nfirst_mature = 2027-01-10\nmature = true\nreviews = 7\nlapses = 1\n";

	assert_eq!(read_mastered(Some(text)).unwrap(), None);
}
