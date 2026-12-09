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

pub(crate) fn fold(text: &str) -> String {
	let mut folded = String::new();
	for letter in text
		.chars()
		.flat_map(char::to_lowercase)
		.nfd()
		.filter(|letter| !COMBINING_MARK.contains(letter))
	{
		match WITHOUT_DECOMPOSITION
			.iter()
			.find(|&&(from, _)| from == letter)
		{
			Some(&(_, replacement)) => folded.push_str(replacement),
			None => folded.push(letter),
		}
	}
	folded
		.trim_matches(|letter: char| letter.is_whitespace() || letter == ',')
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
}
