use serde::Deserialize;

use crate::share::Share;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Referendum {
	pub date: String,
	pub question: String,
	pub recognized: bool,
	#[serde(default)]
	pub source: String,
	pub turnout: Share,
	pub yes: Share,
}
