extern crate alloc;

use alloc::collections::BTreeMap;

use outline::Feature;

const RENAMED_LIST: [(&str, &str); 2] = [("PSX", "PSE"), ("KOS", "XKX")];
const SKIPPED: &str = "ATA";

pub(crate) fn merged_feature_map(feature_list: &[Feature]) -> BTreeMap<String, Feature> {
	let mut merged: BTreeMap<String, Feature> = BTreeMap::new();
	for feature in feature_list
		.iter()
		.filter(|feature| feature.alpha_3 != SKIPPED)
	{
		let alpha_3 = renamed(&feature.alpha_3);
		merged
			.entry(alpha_3.clone())
			.or_insert_with(|| Feature {
				alpha_3,
				name: feature.name.clone(),
				polygon_list: Vec::new(),
			})
			.polygon_list
			.extend(feature.polygon_list.iter().cloned());
	}
	merged
}

fn renamed(alpha_3: &str) -> String {
	RENAMED_LIST
		.iter()
		.find(|&&(from, _to)| from == alpha_3)
		.map_or(alpha_3, |&(_from, to)| to)
		.to_owned()
}
