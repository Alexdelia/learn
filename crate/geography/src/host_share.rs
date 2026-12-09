use serde::Deserialize;

use crate::share::Share;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HostShare {
	pub area: Share,
	pub host: String,
	pub population: Share,
	#[serde(default)]
	pub source: String,
	pub year: u16,
}

pub(crate) fn number_field_list(host_share_list: &[HostShare]) -> [(&'static str, String); 2] {
	let single = host_share_list
		.first()
		.filter(|_| host_share_list.len() == 1);
	[
		(
			"host_population",
			single.map_or_default(|found| percent_text(found.population)),
		),
		(
			"host_area",
			single.map_or_default(|found| percent_text(found.area)),
		),
	]
}

fn percent_text(share: Share) -> String {
	Some(share.whole_percent())
		.filter(|&percent| percent > 0)
		.map_or_default(|percent| percent.to_string())
}
