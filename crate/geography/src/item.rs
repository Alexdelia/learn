use serde::Deserialize;
use subject::Error;

use crate::capital::Capital;
use crate::claim::Claim;
use crate::dated::Dated;
use crate::kind::Kind;
use crate::name::Name;
use crate::status::{Recognition, UnStatus};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Item {
	#[serde(default, rename = "capital")]
	pub capital_list: Vec<Capital>,
	#[serde(default, rename = "claim")]
	pub claim_list: Vec<Claim>,
	pub controller: Option<String>,
	pub hook: Option<String>,
	#[serde(default, rename = "host")]
	pub host_list: Vec<String>,
	pub id: String,
	pub kind: Kind,
	pub name: Name,
	#[serde(default, rename = "picture")]
	pub picture_list: Vec<item::Picture>,
	pub population: Option<Dated<u64>>,
	pub recognition: Option<Recognition>,
	#[serde(default, rename = "sources")]
	pub source_list: Vec<String>,
	#[serde(default, rename = "tags")]
	pub tag_list: Vec<String>,
	#[serde(default)]
	pub un: UnStatus,
}

pub fn parse_item(text: &str) -> Result<Item, Error> {
	toml::from_str(text).map_err(|error| Error::Parse {
		file: "item".to_owned(),
		message: error.to_string(),
	})
}
