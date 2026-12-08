extern crate alloc;

use alloc::collections::BTreeMap;

use subject::{Error, ItemView};

use crate::item::{Item, parse_item};

pub(crate) fn host_map(view_list: &[ItemView]) -> Result<BTreeMap<String, Vec<String>>, Error> {
	let item_list: Vec<Item> = view_list
		.iter()
		.map(|view| parse_item(&view.text))
		.collect::<Result<_, _>>()?;
	let id_by_name = id_by_name(&item_list)?;
	Ok(item_list
		.iter()
		.map(|item| (item.id.clone(), host_id_list(item, &id_by_name)))
		.filter(|pair| !pair.1.is_empty())
		.collect())
}

fn id_by_name(item_list: &[Item]) -> Result<BTreeMap<&str, &str>, Error> {
	let mut id_by_name: BTreeMap<&str, &str> = BTreeMap::new();
	for item in item_list {
		let name = item.name.official.as_str();
		if let Some(first_id) = id_by_name.insert(name, &item.id) {
			return Err(Error::Item {
				id: item.id.clone(),
				message: format!("official name {name} also used by {first_id}"),
			});
		}
	}
	Ok(id_by_name)
}

fn host_id_list(item: &Item, id_by_name: &BTreeMap<&str, &str>) -> Vec<String> {
	item.controller
		.iter()
		.chain(&item.host_list)
		.filter_map(|name| id_by_name.get(name.as_str()))
		.map(|id| (*id).to_owned())
		.collect()
}
