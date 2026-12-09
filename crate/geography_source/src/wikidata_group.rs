extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

const ENDED_KEY_LIST: [&str; 2] = ["codeEnd", "dissolved"];

pub(crate) type Binding = BTreeMap<String, Term>;

#[derive(Deserialize)]
pub(crate) struct Term {
	value: String,
}

#[derive(Default)]
pub(crate) struct Group<'binding> {
	binding_list: Vec<&'binding Binding>,
}

impl<'binding> Group<'binding> {
	pub(crate) fn all(&self, key: &str) -> Vec<String> {
		let value_set: BTreeSet<&str> = self
			.binding_list
			.iter()
			.filter_map(|binding| value(binding, key))
			.collect();
		value_set.into_iter().map(str::to_owned).collect()
	}

	pub(crate) fn first(&self, key: &str) -> Option<String> {
		self.all(key).into_iter().next()
	}

	pub(crate) fn pair_list(
		&self,
		first_key: &str,
		second_key: &str,
	) -> Vec<(&'binding str, &'binding str)> {
		self.binding_list
			.iter()
			.filter_map(|binding| Some((value(binding, first_key)?, value(binding, second_key)?)))
			.collect()
	}

	pub(crate) fn push(&mut self, binding: &'binding Binding) {
		self.binding_list.push(binding);
	}

	pub(crate) fn split(&self, key: &str) -> BTreeMap<String, Self> {
		let mut group_by_value: BTreeMap<String, Self> = BTreeMap::new();
		for binding in &self.binding_list {
			if let Some(found) = value(binding, key) {
				group_by_value
					.entry(entity_id(found))
					.or_default()
					.push(binding);
			}
		}
		group_by_value
	}
}

pub(crate) fn is_current(binding: &Binding) -> bool {
	ENDED_KEY_LIST.iter().all(|key| !binding.contains_key(*key))
}

pub(crate) fn item_id(binding: &Binding) -> String {
	value(binding, "item").map_or_else(String::new, entity_id)
}

pub(crate) fn entity_id(uri: &str) -> String {
	uri.rsplit('/').next().unwrap_or(uri).to_owned()
}

fn value<'binding>(binding: &'binding Binding, key: &str) -> Option<&'binding str> {
	binding.get(key).map(|term| term.value.as_str())
}
