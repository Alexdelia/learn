use chemistry::Chemistry;
use subject::{Subject as _, SubjectName};

use crate::fsrs_path::{fsrs_file, fsrs_section};

#[test]
fn fsrs_section_follows_deck_folder() {
	assert_eq!(fsrs_section(&Chemistry.name()), "deck/chemistry/fsrs");
}

#[test]
fn fsrs_file_is_under_anki() {
	assert_eq!(
		fsrs_file(&Chemistry.name()),
		"anki/deck/chemistry/fsrs.toml"
	);
}

#[test]
fn fsrs_file_follows_subject_deck() {
	let name = SubjectName {
		deck: "learn::geography::country",
		dir: "geography",
		model: "learn-geography",
	};

	assert_eq!(fsrs_file(&name), "anki/deck/geography/country/fsrs.toml");
}
