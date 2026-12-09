use html_text::html_from_text;
use item::picture_field_pair;

use crate::item::Item;

pub(crate) const DESCRIPTION_FIELD_PREFIX: &str = "description";

pub(crate) fn picture_field_list(model: &str, item: &Item, slot: u8) -> [(String, String); 4] {
	let picture = item.picture_list.iter().find(|found| found.slot == slot);
	let [image, kind] = picture_field_pair(model, &item.id, slot, picture);
	[
		image,
		kind,
		(
			format!("caption_{slot}"),
			picture.map_or_default(|found| html_from_text(&found.caption)),
		),
		(
			format!("{DESCRIPTION_FIELD_PREFIX}_{slot}"),
			picture.map_or_default(|found| html_from_text(&found.description)),
		),
	]
}
