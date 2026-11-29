pub(crate) const MASTERED: &str = "mastered";

pub(crate) fn has_tag(tag_list: &[String], tag: &str) -> bool {
	let wanted = tag.to_lowercase();
	tag_list.iter().any(|held| held.to_lowercase() == wanted)
}

pub(crate) fn is_item_tag(tag: &str) -> bool {
	tag.to_lowercase() != MASTERED
}
