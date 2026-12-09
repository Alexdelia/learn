use serde::Deserialize;

use crate::error::Error;
use crate::kind::Kind;
use crate::picture::Picture;
use crate::text_field::TextField;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Discovery {
	#[serde(rename = "where")]
	pub place: Option<String>,
	pub when: Option<String>,
	pub who: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Item {
	pub composition: Option<String>,
	pub discovery: Option<Discovery>,
	pub found_in: Option<String>,
	pub hook: String,
	pub id: String,
	pub kind: Kind,
	pub known_for: Option<String>,
	pub name: String,
	pub name_origin: Option<String>,
	pub name_variant: Option<String>,
	pub number: Option<u16>,
	#[serde(default, rename = "picture")]
	pub picture_list: Vec<Picture>,
	pub radioactive: Option<bool>,
	#[serde(default)]
	pub sources: Vec<String>,
	pub symbol: Option<String>,
	#[serde(default)]
	pub tags: Vec<String>,
	pub uses: Option<String>,
}

impl Item {
	fn discovery_text(&self, part: impl FnOnce(&Discovery) -> Option<&String>) -> Option<&str> {
		self.discovery.as_ref().and_then(part).map(String::as_str)
	}

	#[must_use]
	pub fn picture(&self, slot: u8) -> Option<&Picture> {
		self.picture_list
			.iter()
			.find(|picture| picture.slot == slot)
	}

	#[must_use]
	pub fn text(&self, field: TextField) -> Option<&str> {
		match field {
			TextField::Caption(slot) => self.picture(slot).map(|picture| picture.caption.as_str()),
			TextField::Description(slot) => self
				.picture(slot)
				.map(|picture| picture.description.as_str()),
			TextField::Composition => self.composition.as_deref(),
			TextField::DiscoveryWhen => self.discovery_text(|discovery| discovery.when.as_ref()),
			TextField::DiscoveryWhere => self.discovery_text(|discovery| discovery.place.as_ref()),
			TextField::DiscoveryWho => self.discovery_text(|discovery| discovery.who.as_ref()),
			TextField::FoundIn => self.found_in.as_deref(),
			TextField::Hook => Some(&self.hook),
			TextField::KnownFor => self.known_for.as_deref(),
			TextField::Name => Some(&self.name),
			TextField::NameOrigin => self.name_origin.as_deref(),
			TextField::NameVariant => self.name_variant.as_deref(),
			TextField::Uses => self.uses.as_deref(),
		}
	}
}

pub fn parse_item(text: &str) -> Result<Item, Error> {
	toml::from_str(text).map_err(|error| Error::parse("item", &error))
}
