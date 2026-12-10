use geography::{FLAG_SLOT, Item, MAP_SLOT, MEMORABLE_SLOT_LIST};
use item::Picture;

use crate::html_escape::html_escape;

pub(crate) fn review_entry(item: &Item, warning_list: &[String]) -> String {
	let id = html_escape(&item.id);
	let warning_block = warning_list
		.iter()
		.map(|warning| warning_item(warning))
		.collect::<String>();
	let outline = item.outline.as_ref().map_or_else(String::new, |found| {
		figure(&id, &html_escape(&found.file), "outline", "outline")
	});
	format!(
		"<section>\n<h2>{id}</h2>\n<p>{}</p>\n<p>{}</p>\n<p>framing: {}</p>\n<ul>{warning_block}</ul>\n<div class=\"row\">{}{}{outline}{}</div>\n</section>\n",
		html_escape(&item.name.official),
		area_text(item),
		framing_text(item),
		slot_figure(item, FLAG_SLOT, "flag"),
		slot_figure(item, MAP_SLOT, "map"),
		memorable_figure(item),
	)
}

fn warning_item(warning: &str) -> String {
	format!("<li class=\"warning\">{}</li>", html_escape(warning))
}

fn area_text(item: &Item) -> String {
	item.area.as_ref().map_or_else(
		|| "area: none".to_owned(),
		|area| format!("area: {} km2 ({})", area.value, area.year),
	)
}

fn framing_text(item: &Item) -> String {
	picture_at(item, MAP_SLOT)
		.and_then(|picture| picture.framing)
		.map_or_else(|| "none".to_owned(), |framing| framing.to_string())
}

fn picture_at(item: &Item, slot: u8) -> Option<&Picture> {
	item.picture_list
		.iter()
		.find(|picture| picture.slot == slot)
}

fn slot_figure(item: &Item, slot: u8, label: &str) -> String {
	picture_at(item, slot).map_or_else(String::new, |picture| {
		figure(
			&html_escape(&item.id),
			&html_escape(&picture.file),
			label,
			label,
		)
	})
}

fn memorable_figure(item: &Item) -> String {
	MEMORABLE_SLOT_LIST
		.iter()
		.filter_map(|slot| picture_at(item, *slot))
		.map(|picture| {
			let caption = format!(
				"<b>{}</b> {}",
				html_escape(&picture.caption),
				html_escape(&picture.description)
			);
			figure(
				&html_escape(&item.id),
				&html_escape(&picture.file),
				&html_escape(&picture.caption),
				&caption,
			)
		})
		.collect()
}

fn figure(id: &str, file: &str, alt: &str, caption: &str) -> String {
	format!(
		"<figure><img src=\"../geography/{id}/{file}\" alt=\"{alt}\"><figcaption>{caption}</figcaption></figure>"
	)
}
