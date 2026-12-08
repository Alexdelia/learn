const DECK_PREFIX: &str = "learn::";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SubjectName {
	pub deck: &'static str,
	pub dir: &'static str,
	pub model: &'static str,
}

impl SubjectName {
	#[must_use]
	pub fn deck_folder(&self) -> String {
		self.deck
			.strip_prefix(DECK_PREFIX)
			.unwrap_or(self.deck)
			.replace("::", "/")
	}
}
