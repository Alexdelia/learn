const YEAR_DIGIT: usize = 4;

pub(crate) fn wikidata_year(time: &str) -> Option<u16> {
	time.chars()
		.take(YEAR_DIGIT)
		.collect::<String>()
		.parse()
		.ok()
}
