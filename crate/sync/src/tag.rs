pub(crate) fn has_tag(tag_list: &[String], tag: &str) -> bool {
	let wanted = tag.to_lowercase();
	tag_list.iter().any(|held| held.to_lowercase() == wanted)
}
