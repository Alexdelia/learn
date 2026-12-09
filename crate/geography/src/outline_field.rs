use item::image_html;

use crate::item::Item;
use crate::outline_media::outline_media_name;

pub(crate) const OUTLINE_FIELD: &str = "outline";

pub(crate) fn outline_field(model: &str, item: &Item) -> String {
	item.outline
		.as_ref()
		.map_or_default(|found| image_html(&outline_media_name(model, &item.id, found)))
}
