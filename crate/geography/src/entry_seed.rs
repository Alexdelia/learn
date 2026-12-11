use item::set_value;
use toml_edit::{Array, DocumentMut, Item, Table, Value};

const COUNTRY: &str = "country";
const TODO_TAG: &str = "todo";

#[must_use]
pub fn entry_seed(id: &str, label: &str) -> DocumentMut {
	let mut name = Table::new();
	set_value(&mut name, "official", Value::from(label));
	let mut document = DocumentMut::new();
	set_value(document.as_table_mut(), "id", Value::from(id));
	set_value(document.as_table_mut(), "kind", Value::from(COUNTRY));
	set_value(
		document.as_table_mut(),
		"tags",
		Value::from(Array::from_iter([TODO_TAG])),
	);
	let _previous = document.insert("name", Item::Table(name));
	document
}
