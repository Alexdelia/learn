const DECK_PREFIX: &str = "learn::";

pub(crate) fn deck_folder(deck: &str) -> String {
	deck.strip_prefix(DECK_PREFIX)
		.unwrap_or(deck)
		.replace("::", "/")
}
