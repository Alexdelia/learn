use crate::decode_entity::decode_entity;
use crate::strip_tag::strip_tag;

#[must_use]
pub fn text_from_html(html: &str) -> String {
	decode_entity(&strip_tag(html))
}
