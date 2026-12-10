extern crate alloc;

use alloc::collections::BTreeMap;

use outline::Feature;

use crate::alpha_3_alias::wikidata_alpha_3;

const SKIPPED: &str = "ATA";

pub(crate) fn merged_feature_map(feature_list: &[Feature]) -> BTreeMap<String, Feature> {
	let mut merged: BTreeMap<String, Feature> = BTreeMap::new();
	for feature in feature_list
		.iter()
		.filter(|feature| feature.alpha_3 != SKIPPED)
	{
		let alpha_3 = wikidata_alpha_3(&feature.alpha_3).to_owned();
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
