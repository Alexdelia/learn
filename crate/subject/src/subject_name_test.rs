use crate::subject_name::SubjectName;

fn named(deck: &'static str) -> SubjectName {
	SubjectName {
		deck,
		dir: "dir",
		model: "model",
	}
}

#[test]
fn deck_folder_strips_learn_prefix() {
	assert_eq!(named("learn::chemistry").deck_folder(), "chemistry");
}

#[test]
fn deck_folder_turns_nesting_into_path() {
	assert_eq!(named("learn::a::b").deck_folder(), "a/b");
}

#[test]
fn deck_folder_keeps_deck_without_prefix() {
	assert_eq!(named("other::a").deck_folder(), "other/a");
}
