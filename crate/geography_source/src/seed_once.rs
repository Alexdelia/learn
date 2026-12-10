use item::set_value;
use toml_edit::{Array, ArrayOfTables, Item, Table, Value};

use crate::import_entry::Entry;
use crate::wikidata_entity::wikidata_entity_url;
use crate::wikidata_row::{Currency, Driving, WikidataRow};

pub(crate) fn seed_once(entry: &mut Entry<'_>, row: &WikidataRow) {
	seed_code(entry, row);
	seed_currency(entry, row);
	seed_driving(entry, row);
	seed_wikipedia(entry, row);
}

fn seed_code(entry: &mut Entry<'_>, row: &WikidataRow) {
	if entry.document.contains_key("code") {
		return;
	}
	let mut code = Table::new();
	set_value(&mut code, "alpha_2", Value::from(row.alpha_2.as_str()));
	set_value(&mut code, "alpha_3", Value::from(row.alpha_3.as_str()));
	if !row.tld.is_empty() {
		let tld_list = Array::from_iter(row.tld.iter().map(String::as_str));
		set_value(&mut code, "tld", Value::from(tld_list));
	}
	set_optional(&mut code, "ioc", row.ioc.as_deref());
	set_optional(&mut code, "phone", row.phone.as_deref());
	set_optional(&mut code, "vehicle", row.vehicle.as_deref());
	set_value(
		&mut code,
		"source",
		Value::from(wikidata_entity_url(&row.qid)),
	);
	let _previous = entry.document.insert("code", Item::Table(code));
}

fn seed_currency(entry: &mut Entry<'_>, row: &WikidataRow) {
	if entry.document.contains_key("currency") || row.currency.is_empty() {
		return;
	}
	let mut currency_list = ArrayOfTables::new();
	for currency in &row.currency {
		currency_list.push(currency_table(currency));
	}
	let _previous = entry
		.document
		.insert("currency", Item::ArrayOfTables(currency_list));
}

fn currency_table(currency: &Currency) -> Table {
	let mut table = Table::new();
	set_value(&mut table, "name", Value::from(currency.name.as_str()));
	set_optional(&mut table, "code", currency.code.as_deref());
	set_optional(&mut table, "symbol", currency.symbol.as_deref());
	table
}

fn set_optional(table: &mut Table, key: &str, text: Option<&str>) {
	if let Some(found) = text {
		set_value(table, key, Value::from(found));
	}
}

fn seed_driving(entry: &mut Entry<'_>, row: &WikidataRow) {
	if let Some(driving) = row.driving
		&& !entry.document.contains_key("driving")
	{
		let side = match driving {
			Driving::Left => "left",
			Driving::Right => "right",
		};
		set_value(entry.document.as_table_mut(), "driving", Value::from(side));
	}
}

fn seed_wikipedia(entry: &mut Entry<'_>, row: &WikidataRow) {
	if let Some(title) = row.wikipedia.as_deref()
		&& !entry.document.contains_key("wikipedia")
	{
		set_value(
			entry.document.as_table_mut(),
			"wikipedia",
			Value::from(title),
		);
	}
}
