pub(crate) fn name_in_text(name: &str, text: &str) -> bool {
	let lower_name = name.to_lowercase();
	let lower_text = text.to_lowercase();
	!lower_name.is_empty()
		&& lower_text
			.match_indices(&lower_name)
			.any(|(start, found)| is_whole_word(&lower_text, start, found))
}

fn is_whole_word(text: &str, start: usize, found: &str) -> bool {
	let (head, rest) = text.split_at_checked(start).unwrap_or_default();
	let tail = rest.strip_prefix(found).unwrap_or_default();
	!head.chars().next_back().is_some_and(char::is_alphanumeric)
		&& !tail.chars().next().is_some_and(char::is_alphanumeric)
}
