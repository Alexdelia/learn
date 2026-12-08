use core::ops::RangeInclusive;

const COMBINING_MARK: RangeInclusive<char> = '\u{300}'..='\u{36f}';

pub(crate) fn fold(text: &str) -> String {
	let folded: String = text
		.chars()
		.flat_map(char::to_lowercase)
		.filter(|letter| !COMBINING_MARK.contains(letter))
		.map(strip_accent)
		.collect();
	folded
		.trim_matches(|letter: char| letter.is_whitespace() || letter == ',')
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
}

const fn strip_accent(letter: char) -> char {
	match letter {
		'\u{e0}'..='\u{e5}' | '\u{101}' => 'a',
		'\u{e7}' | '\u{10d}' | '\u{107}' => 'c',
		'\u{111}' => 'd',
		'\u{e8}'..='\u{eb}' | '\u{113}' | '\u{11b}' => 'e',
		'\u{11f}' => 'g',
		'\u{ec}'..='\u{ef}' | '\u{12b}' | '\u{131}' => 'i',
		'\u{142}' => 'l',
		'\u{f1}' | '\u{144}' => 'n',
		'\u{f2}'..='\u{f6}' | '\u{f8}' | '\u{14d}' | '\u{151}' => 'o',
		'\u{159}' => 'r',
		'\u{161}' | '\u{15b}' | '\u{15f}' | '\u{219}' => 's',
		'\u{163}' | '\u{21b}' => 't',
		'\u{f9}'..='\u{fc}' | '\u{16b}' | '\u{171}' => 'u',
		'\u{fd}' | '\u{ff}' => 'y',
		'\u{17a}' | '\u{17c}' | '\u{17e}' => 'z',
		'\u{2019}' => '\'',
		other => other,
	}
}
