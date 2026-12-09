use serde::Deserialize;
use subject::Error;

use crate::capital::Capital;
use crate::claim::Claim;
use crate::code::Code;
use crate::conflict::Conflict;
use crate::currency::Currency;
use crate::dated::Dated;
use crate::driving::Driving;
use crate::government::Government;
use crate::host_share::HostShare;
use crate::independence::Independence;
use crate::kind::Kind;
use crate::language::Language;
use crate::name::Name;
use crate::outline::Outline;
use crate::referendum::Referendum;
use crate::religion::Religion;
use crate::status::{Recognition, UnStatus};
use crate::tenth::Tenth;
use crate::world_rank::WorldRank;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Item {
	pub area: Option<Dated<Tenth>>,
	#[serde(default, rename = "capital")]
	pub capital_list: Vec<Capital>,
	#[serde(default, rename = "claim")]
	pub claim_list: Vec<Claim>,
	pub code: Option<Code>,
	#[serde(default, rename = "conflict")]
	pub conflict_list: Vec<Conflict>,
	pub controller: Option<String>,
	#[serde(default, rename = "currency")]
	pub currency_list: Vec<Currency>,
	pub demonym: Option<String>,
	pub driving: Option<Driving>,
	pub government: Option<Government>,
	#[serde(default, rename = "host")]
	pub host_list: Vec<String>,
	#[serde(default, rename = "host_share")]
	pub host_share_list: Vec<HostShare>,
	pub id: String,
	pub independence: Option<Independence>,
	pub kind: Kind,
	#[serde(default)]
	pub language: Language,
	pub name: Name,
	pub outline: Option<Outline>,
	#[serde(default, rename = "picture")]
	pub picture_list: Vec<item::Picture>,
	pub population: Option<Dated<u64>>,
	pub recognition: Option<Recognition>,
	#[serde(default, rename = "referendum")]
	pub referendum_list: Vec<Referendum>,
	#[serde(default, rename = "religion")]
	pub religion_list: Vec<Religion>,
	#[serde(default, rename = "script")]
	pub script_list: Vec<String>,
	#[serde(default, rename = "sources")]
	pub source_list: Vec<String>,
	#[serde(default, rename = "tags")]
	pub tag_list: Vec<String>,
	#[serde(default)]
	pub un: UnStatus,
	pub wikipedia: Option<String>,
	#[serde(default)]
	pub world_rank: WorldRank,
}

pub fn parse_item(text: &str) -> Result<Item, Error> {
	toml::from_str(text).map_err(|error| Error::Parse {
		file: "item".to_owned(),
		message: error.to_string(),
	})
}
