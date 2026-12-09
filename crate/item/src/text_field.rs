#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TextField {
	Caption(u8),
	Composition,
	Description(u8),
	DiscoveryWhen,
	DiscoveryWhere,
	DiscoveryWho,
	FoundIn,
	Hook,
	KnownFor,
	Name,
	NameOrigin,
	NameVariant,
	Uses,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Location {
	Nested(&'static str, &'static str),
	Picture(u8, &'static str),
	Top(&'static str),
}

impl TextField {
	pub const ALL: [Self; 17] = [
		Self::Name,
		Self::NameVariant,
		Self::Hook,
		Self::Composition,
		Self::NameOrigin,
		Self::DiscoveryWho,
		Self::DiscoveryWhen,
		Self::DiscoveryWhere,
		Self::FoundIn,
		Self::Uses,
		Self::KnownFor,
		Self::Caption(1),
		Self::Caption(2),
		Self::Caption(3),
		Self::Caption(4),
		Self::Caption(5),
		Self::Caption(6),
	];

	pub(crate) const fn location(self) -> Location {
		match self {
			Self::Caption(slot) => Location::Picture(slot, "caption"),
			Self::Description(slot) => Location::Picture(slot, "description"),
			Self::Composition => Location::Top("composition"),
			Self::DiscoveryWhen => Location::Nested("discovery", "when"),
			Self::DiscoveryWhere => Location::Nested("discovery", "where"),
			Self::DiscoveryWho => Location::Nested("discovery", "who"),
			Self::FoundIn => Location::Top("found_in"),
			Self::Hook => Location::Top("hook"),
			Self::KnownFor => Location::Top("known_for"),
			Self::Name => Location::Top("name"),
			Self::NameOrigin => Location::Top("name_origin"),
			Self::NameVariant => Location::Top("name_variant"),
			Self::Uses => Location::Top("uses"),
		}
	}

	#[must_use]
	pub fn note_name(self) -> String {
		match self.location() {
			Location::Nested(table, key) => format!("{table}_{key}"),
			Location::Picture(slot, key) => format!("{key}_{slot}"),
			Location::Top(key) => key.to_owned(),
		}
	}

	#[must_use]
	pub const fn required(self) -> bool {
		matches!(self, Self::Name | Self::Hook | Self::Caption(_))
	}
}
