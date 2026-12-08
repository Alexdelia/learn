use crate::dated::Dated;
use crate::recognition_text::{count_phrase, section};
use crate::status::Recognition;

fn recognition(not_recognized_by: &[&str]) -> Recognition {
	Recognition {
		count: Dated {
			value: 113,
			year: 2024,
			source: "https://example.org/rec".to_owned(),
		},
		not_recognized_by: not_recognized_by
			.iter()
			.map(|name| (*name).to_owned())
			.collect(),
	}
}

#[test]
fn count_phrase_is_over_193() {
	assert_eq!(count_phrase(113), "recognized by 113/193 UN members");
}

#[test]
fn section_shows_count_year_and_full_list() {
	assert_eq!(
		section(&recognition(&["Serbia", "Russia"])),
		"recognized by 113/193 UN members (2024)\nnot recognized by: Serbia, Russia"
	);
}

#[test]
fn section_without_refusal_has_one_line() {
	assert_eq!(
		section(&recognition(&[])),
		"recognized by 113/193 UN members (2024)"
	);
}
