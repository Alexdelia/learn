use core::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Flag {
	Blue = 4,
	Green = 3,
	Orange = 2,
	Pink = 5,
	Purple = 7,
	Red = 1,
	Turquoise = 6,
}

impl Flag {
	#[must_use]
	pub fn from_name(name: &str) -> Option<Self> {
		match name {
			"red" => Some(Self::Red),
			"orange" => Some(Self::Orange),
			"green" => Some(Self::Green),
			"blue" => Some(Self::Blue),
			"pink" => Some(Self::Pink),
			"turquoise" => Some(Self::Turquoise),
			"purple" => Some(Self::Purple),
			_ => None,
		}
	}

	#[must_use]
	pub const fn from_number(number: u8) -> Option<Self> {
		match number {
			1 => Some(Self::Red),
			2 => Some(Self::Orange),
			3 => Some(Self::Green),
			4 => Some(Self::Blue),
			5 => Some(Self::Pink),
			6 => Some(Self::Turquoise),
			7 => Some(Self::Purple),
			_ => None,
		}
	}

	#[must_use]
	pub const fn name(self) -> &'static str {
		match self {
			Self::Red => "red",
			Self::Orange => "orange",
			Self::Green => "green",
			Self::Blue => "blue",
			Self::Pink => "pink",
			Self::Turquoise => "turquoise",
			Self::Purple => "purple",
		}
	}

	#[must_use]
	pub const fn number(self) -> u8 {
		match self {
			Self::Red => 1,
			Self::Orange => 2,
			Self::Green => 3,
			Self::Blue => 4,
			Self::Pink => 5,
			Self::Turquoise => 6,
			Self::Purple => 7,
		}
	}
}

impl fmt::Display for Flag {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(self.name())
	}
}
