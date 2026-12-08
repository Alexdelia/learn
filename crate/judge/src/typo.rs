const MIN_LETTER_COUNT: usize = 5;
const MAX_DISTANCE: usize = 2;

pub(crate) fn is_typo(typed: &str, expected: &str) -> bool {
	expected
		.chars()
		.filter(|letter| letter.is_alphabetic())
		.count()
		>= MIN_LETTER_COUNT
		&& matches!(distance(typed, expected), 1..=MAX_DISTANCE)
}

fn distance(left: &str, right: &str) -> usize {
	let right_list: Vec<char> = right.chars().collect();
	let first_row: Vec<usize> = (0..=right_list.len()).collect();
	left.chars()
		.enumerate()
		.fold(first_row, |previous, (index, letter)| {
			next_row(&previous, &right_list, index.saturating_add(1), letter)
		})
		.last()
		.copied()
		.unwrap_or_default()
}

fn next_row(previous: &[usize], right_list: &[char], start: usize, letter: char) -> Vec<usize> {
	previous
		.iter()
		.zip(previous.iter().skip(1))
		.zip(right_list)
		.fold(vec![start], |mut row, ((diagonal, above), other)| {
			let before = row.last().copied().unwrap_or_default();
			let substitution = diagonal.saturating_add(usize::from(letter != *other));
			row.push(
				substitution
					.min(above.saturating_add(1))
					.min(before.saturating_add(1)),
			);
			row
		})
}
