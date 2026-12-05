use crate::fsrs_path::{fsrs_file, fsrs_section};

#[test]
fn fsrs_section_follows_deck_folder() {
	assert_eq!(fsrs_section(), "deck/chemistry/fsrs");
}

#[test]
fn fsrs_file_is_under_anki() {
	assert_eq!(fsrs_file(), "anki/deck/chemistry/fsrs.toml");
}
