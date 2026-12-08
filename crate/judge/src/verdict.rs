#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Color {
	Green,
	Orange,
	Red,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Verdict {
	pub color: Color,
	pub message: String,
}

impl Verdict {
	#[must_use]
	pub fn new(color: Color, message: &str) -> Self {
		Self {
			color,
			message: String::from(message),
		}
	}

	pub(crate) fn no_answer() -> Self {
		Self::new(Color::Red, "no answer")
	}
}
