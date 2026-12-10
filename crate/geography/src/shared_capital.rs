extern crate alloc;

use alloc::collections::BTreeMap;

use crate::item::Item;

pub(crate) fn shared_capital_warning_map(
	item_list: &[(&str, &Item)],
) -> BTreeMap<String, Vec<String>> {
	let mut warning_map: BTreeMap<String, Vec<String>> = BTreeMap::new();
	for (city, id_list) in id_list_by_city(item_list) {
		for id in &id_list {
			let warning_list = warning_map.entry((*id).to_owned()).or_default();
			for other in id_list.iter().filter(|other| *other != id) {
				warning_list.push(format!("capital {city} also capital of {other}"));
			}
		}
	}
	warning_map.retain(|_id, warning_list| !warning_list.is_empty());
	warning_map
}

fn id_list_by_city<'item>(
	item_list: &[(&'item str, &'item Item)],
) -> BTreeMap<&'item str, Vec<&'item str>> {
	let mut id_list_by_city: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
	for &(id, item) in item_list {
		for capital in &item.capital_list {
			let id_list = id_list_by_city.entry(capital.city.as_str()).or_default();
			if !id_list.contains(&id) {
				id_list.push(id);
			}
		}
	}
	id_list_by_city
}
