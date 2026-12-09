use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WorldRank {
	pub area: Option<u16>,
	pub population: Option<u16>,
}
