const GROUP_SIZE: usize = 3;

#[must_use]
pub(crate) fn label(value: u64, year: u16) -> String {
	format!("{} ({year})", judge::short_number(value))
}

#[must_use]
pub(crate) fn exact(value: u64) -> String {
	let digit_list: Vec<char> = value.to_string().chars().collect();
	digit_list
		.rchunks(GROUP_SIZE)
		.rev()
		.map(|group| group.iter().collect::<String>())
		.collect::<Vec<String>>()
		.join(",")
}
