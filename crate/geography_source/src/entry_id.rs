use unicode_normalization::UnicodeNormalization as _;
use unicode_normalization::char::is_combining_mark;

const SEPARATOR: char = '_';

pub(crate) fn entry_id(label: &str) -> String {
	label
		.nfd()
		.filter(|&character| !is_combining_mark(character))
		.map(|character| {
			if character.is_ascii_alphanumeric() {
				character.to_ascii_lowercase()
			} else {
				SEPARATOR
			}
		})
		.collect::<String>()
		.split(SEPARATOR)
		.filter(|part| !part.is_empty())
		.collect::<Vec<_>>()
		.join(&SEPARATOR.to_string())
}
