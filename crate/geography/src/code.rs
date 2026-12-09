use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Code {
	pub alpha_2: Option<String>,
	pub alpha_3: Option<String>,
	pub ioc: Option<String>,
	pub phone: Option<String>,
	#[serde(default)]
	pub source: String,
	#[serde(default, rename = "tld")]
	pub tld_list: Vec<String>,
	pub vehicle: Option<String>,
}
