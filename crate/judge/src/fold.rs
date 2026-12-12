use core::ops::RangeInclusive;

use unicode_normalization::UnicodeNormalization as _;

const COMBINING_MARK: RangeInclusive<char> = '\u{300}'..='\u{36f}';
const WITHOUT_DECOMPOSITION: [(char, &str); 8] = [
	('\u{f8}', "o"),
	('\u{142}', "l"),
	('\u{111}', "d"),
	('\u{131}', "i"),
	('\u{df}', "ss"),
	('\u{e6}', "ae"),
	('\u{2bb}', ""),
	('\u{2019}', "'"),
];

pub(crate) fn fold_letter(letter: char) -> String {
	let mut folded = String::new();
	for part in letter
		.to_lowercase()
		.nfd()
		.filter(|part| !COMBINING_MARK.contains(part))
	{
		match WITHOUT_DECOMPOSITION
			.iter()
			.find(|&&(from, _)| from == part)
		{
			Some(&(_, replacement)) => folded.push_str(replacement),
			None => folded.push(part),
		}
	}
	folded
}

pub(crate) fn fold(text: &str) -> String {
	text.chars()
		.map(fold_letter)
		.collect::<String>()
		.trim_matches(|letter: char| letter.is_whitespace() || letter == ',')
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
}
