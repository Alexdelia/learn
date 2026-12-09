use crate::item::{Item, parse_item};
use crate::warning::{Warning, warning_list};

fn item(area: Option<u64>, framing: Option<&str>) -> Item {
	let area_text = area.map_or_else(String::new, |value| {
		format!("\n[area]\nvalue = {value}\nyear = 2024\nsource = \"https://s\"\n")
	});
	let framing_text = framing.map_or_else(String::new, |value| format!("framing = \"{value}\"\n"));
	parse_item(&format!(
		"id = \"x\"\nkind = \"country\"\nun = \"member\"\n\n[name]\nofficial = \"X\"\n{area_text}\n[[picture]]\nslot = 2\nkind = \"map\"\nfile = \"picture-2.svg\"\n{framing_text}"
	))
	.unwrap()
}

#[test]
fn small_area_on_globe_warns() {
	assert_eq!(
		warning_list(&item(Some(29_999), Some("globe"))),
		[Warning::SmallOnGlobe { area: 29_999 }]
	);
}

#[test]
fn small_area_inset_quiet() {
	assert_eq!(
		warning_list(&item(Some(29_999), Some("inset"))),
		Vec::<Warning>::new()
	);
}

#[test]
fn large_area_globe_quiet() {
	assert_eq!(
		warning_list(&item(Some(30_000), Some("globe"))),
		Vec::<Warning>::new()
	);
}

#[test]
fn no_area_quiet() {
	assert_eq!(
		warning_list(&item(None, Some("globe"))),
		Vec::<Warning>::new()
	);
}

#[test]
fn map_without_framing_warns() {
	assert_eq!(
		warning_list(&item(Some(30_000), None)),
		[Warning::MapWithoutFraming]
	);
}

#[test]
fn messages_name_the_cause() {
	assert_eq!(
		Warning::SmallOnGlobe { area: 12 }.to_string(),
		"12 km2 is too small for a globe map, use an inset"
	);
	assert_eq!(Warning::MapWithoutFraming.to_string(), "map has no framing");
}

#[test]
fn several_maps_warn_once_each() {
	let mut two = item(Some(100), Some("globe"));
	let globe = two.picture_list[0].clone();
	let unframed = item::Picture {
		framing: None,
		slot: 3,
		..globe.clone()
	};
	two.picture_list.extend([globe, unframed.clone(), unframed]);

	assert_eq!(
		warning_list(&two),
		[
			Warning::MapWithoutFraming,
			Warning::SmallOnGlobe { area: 100 }
		]
	);
}
