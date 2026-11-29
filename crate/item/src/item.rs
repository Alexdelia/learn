use serde::Deserialize;

use crate::error::Error;
use crate::kind::Kind;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Image {
	#[serde(default)]
	pub author: String,
	#[serde(default)]
	pub caption: String,
	pub file: String,
	#[serde(default)]
	pub license: String,
	#[serde(default)]
	pub source: String,
}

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
	pub image: Image,
	pub kind: Kind,
	pub known_for: Option<String>,
	pub name: String,
	pub name_origin: Option<String>,
	pub number: Option<u16>,
	pub radioactive: Option<bool>,
	#[serde(default)]
	pub sources: Vec<String>,
	pub symbol: Option<String>,
	#[serde(default)]
	pub tags: Vec<String>,
	pub uses: Option<String>,
}

pub fn parse_item(text: &str) -> Result<Item, Error> {
	toml::from_str(text).map_err(|error| Error::parse("item", &error))
}
