use crate::step::DECK;

const DECK_PREFIX: &str = "learn::";

pub(crate) fn fsrs_section() -> String {
	format!("deck/{}/fsrs", deck_folder(DECK))
}

pub(crate) fn fsrs_file() -> String {
	format!("anki/{}.toml", fsrs_section())
}

fn deck_folder(deck: &str) -> String {
	deck.strip_prefix(DECK_PREFIX)
		.unwrap_or(deck)
		.replace("::", "/")
}
