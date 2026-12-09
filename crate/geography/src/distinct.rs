#[must_use]
pub(crate) fn distinct<'text, L>(text_list: L) -> Vec<&'text str>
where
	L: IntoIterator<Item = &'text str>,
{
	let mut kept: Vec<&str> = Vec::new();
	for text in text_list {
		if !kept.contains(&text) {
			kept.push(text);
		}
	}
	kept
}
