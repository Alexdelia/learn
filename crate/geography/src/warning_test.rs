use crate::item::{Item, parse_item};
use crate::warning::{Warning, warning_list};

fn item(framing: Option<&str>) -> Item {
	let framing_text = framing.map_or_else(String::new, |value| format!("framing = \"{value}\"\n"));
	parse_item(&format!(
		"id = \"x\"\nkind = \"country\"\nun = \"member\"\n\n[name]\nofficial = \"X\"\n\n[[picture]]\nslot = 2\nkind = \"map\"\nfile = \"picture-2.svg\"\n{framing_text}"
	))
	.unwrap()
}

#[test]
fn framed_map_quiet() {
	assert_eq!(warning_list(&item(Some("globe"))), Vec::<Warning>::new());
}

#[test]
fn map_without_framing_warns() {
	assert_eq!(warning_list(&item(None)), [Warning::MapWithoutFraming]);
}

#[test]
fn message_names_the_cause() {
	assert_eq!(Warning::MapWithoutFraming.to_string(), "map has no framing");
}

#[test]
fn several_unframed_maps_warn_once() {
	let mut two = item(None);
	let unframed = item::Picture {
		slot: 3,
		..two.picture_list[0].clone()
	};
	two.picture_list.push(unframed);

	assert_eq!(warning_list(&two), [Warning::MapWithoutFraming]);
}
