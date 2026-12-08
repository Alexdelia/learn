use subject::SubjectName;

pub(crate) fn fsrs_section(name: &SubjectName) -> String {
	format!("deck/{}/fsrs", name.deck_folder())
}

pub(crate) fn fsrs_file(name: &SubjectName) -> String {
	format!("anki/{}.toml", fsrs_section(name))
}
