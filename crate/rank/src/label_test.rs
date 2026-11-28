use crate::label::label;

#[test]
fn most_and_least_known() {
	assert_eq!(label(89, 118), "89th most known / 30th least known of 118");
}

#[test]
fn ordinal_suffix() {
	let result: Vec<String> = [1, 2, 3, 4, 11, 12, 13, 21, 22, 101, 111, 112]
		.into_iter()
		.map(|rank| label(rank, rank))
		.map(|text| text.split(' ').next().unwrap_or_default().to_owned())
		.collect();

	assert_eq!(
		result,
		[
			"1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "22nd", "101st", "111th",
			"112th"
		]
	);
}
