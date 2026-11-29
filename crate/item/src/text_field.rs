use crate::item::{Discovery, Item};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TextField {
	Caption,
	Composition,
	DiscoveryWhen,
	DiscoveryWhere,
	DiscoveryWho,
	FoundIn,
	Hook,
	KnownFor,
	Name,
	NameOrigin,
	Uses,
}

impl TextField {
	pub const ALL: [Self; 11] = [
		Self::Name,
		Self::Hook,
		Self::Composition,
		Self::NameOrigin,
		Self::DiscoveryWho,
		Self::DiscoveryWhen,
		Self::DiscoveryWhere,
		Self::FoundIn,
		Self::Uses,
		Self::KnownFor,
		Self::Caption,
	];

	pub(crate) const fn location(self) -> (Option<&'static str>, &'static str) {
		match self {
			Self::Caption => (Some("image"), "caption"),
			Self::Composition => (None, "composition"),
			Self::DiscoveryWhen => (Some("discovery"), "when"),
			Self::DiscoveryWhere => (Some("discovery"), "where"),
			Self::DiscoveryWho => (Some("discovery"), "who"),
			Self::FoundIn => (None, "found_in"),
			Self::Hook => (None, "hook"),
			Self::KnownFor => (None, "known_for"),
			Self::Name => (None, "name"),
			Self::NameOrigin => (None, "name_origin"),
			Self::Uses => (None, "uses"),
		}
	}

	#[must_use]
	pub const fn note_name(self) -> &'static str {
		match self {
			Self::Caption => "caption",
			Self::Composition => "composition",
			Self::DiscoveryWhen => "discovery_when",
			Self::DiscoveryWhere => "discovery_where",
			Self::DiscoveryWho => "discovery_who",
			Self::FoundIn => "found_in",
			Self::Hook => "hook",
			Self::KnownFor => "known_for",
			Self::Name => "name",
			Self::NameOrigin => "name_origin",
			Self::Uses => "uses",
		}
	}

	#[must_use]
	pub const fn required(self) -> bool {
		matches!(self, Self::Name | Self::Hook | Self::Caption)
	}
}

impl Item {
	fn discovery_text(&self, part: impl FnOnce(&Discovery) -> Option<&String>) -> Option<&str> {
		self.discovery.as_ref().and_then(part).map(String::as_str)
	}

	#[must_use]
	pub fn text(&self, field: TextField) -> Option<&str> {
		match field {
			TextField::Caption => Some(&self.image.caption),
			TextField::Composition => self.composition.as_deref(),
			TextField::DiscoveryWhen => self.discovery_text(|discovery| discovery.when.as_ref()),
			TextField::DiscoveryWhere => self.discovery_text(|discovery| discovery.place.as_ref()),
			TextField::DiscoveryWho => self.discovery_text(|discovery| discovery.who.as_ref()),
			TextField::FoundIn => self.found_in.as_deref(),
			TextField::Hook => Some(&self.hook),
			TextField::KnownFor => self.known_for.as_deref(),
			TextField::Name => Some(&self.name),
			TextField::NameOrigin => self.name_origin.as_deref(),
			TextField::Uses => self.uses.as_deref(),
		}
	}
}
