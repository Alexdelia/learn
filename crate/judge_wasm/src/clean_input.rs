pub(crate) fn clean(text: &str) -> String {
	text.chars()
		.map(|letter| if letter.is_control() { ' ' } else { letter })
		.collect()
}
