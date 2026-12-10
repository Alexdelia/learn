use item::set_value;
use toml_edit::{ArrayOfTables, Item, Table, Value};

use crate::import_entry::Entry;
use crate::import_source::RowSource;
use crate::number_value::{decimal_value, integer_value};
use crate::pew::PEW_URL;
use crate::pew_row::PewRow;

pub(crate) fn import_religion(entry: &mut Entry<'_>, source: &RowSource<'_>) {
	let latest = latest_row_list(&source.pew_list);
	if latest.is_empty() || has_agent_religion(entry) {
		return;
	}
	let position = entry
		.document
		.get("religion")
		.and_then(Item::as_array_of_tables)
		.and_then(|old| old.iter().filter_map(Table::position).min());
	let mut religion_list = ArrayOfTables::new();
	for row in latest {
		religion_list.push(religion_table(row, position));
	}
	let _previous = entry
		.document
		.insert("religion", Item::ArrayOfTables(religion_list));
}

fn latest_row_list<'source>(pew_list: &[&'source PewRow]) -> Vec<&'source PewRow> {
	let latest = pew_list.iter().map(|pew| pew.year).max();
	pew_list
		.iter()
		.filter(|pew| Some(pew.year) == latest && pew.share > 0)
		.copied()
		.collect()
}

fn has_agent_religion(entry: &Entry<'_>) -> bool {
	entry
		.document
		.get("religion")
		.is_some_and(|religion| !is_pew_only(religion))
}

fn is_pew_only(religion: &Item) -> bool {
	religion.as_array_of_tables().is_some_and(|table_list| {
		table_list
			.iter()
			.all(|table| table.get("source").and_then(Item::as_str) == Some(PEW_URL))
	})
}

fn religion_table(pew: &PewRow, position: Option<isize>) -> Table {
	let mut table = Table::new();
	set_value(&mut table, "group", Value::from(pew.group.to_string()));
	set_value(&mut table, "share", decimal_value(u64::from(pew.share)));
	set_value(&mut table, "year", integer_value(u64::from(pew.year)));
	set_value(&mut table, "source", Value::from(PEW_URL));
	table.set_position(position);
	table
}
