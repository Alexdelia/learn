pub(crate) fn ascii_escaped(json: &str) -> String {
	json.chars().map(ascii_character).collect()
}

fn ascii_character(character: char) -> String {
	if character.is_ascii() {
		return character.to_string();
	}
	character
		.encode_utf16(&mut [0; 2])
		.iter()
		.map(|unit| format!("\\u{unit:04x}"))
		.collect::<Vec<String>>()
		.concat()
}
