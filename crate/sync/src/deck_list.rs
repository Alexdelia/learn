use core::iter::once;

use subject::SubjectName;

const PARENT_DECK: &str = "learn";

pub(crate) fn deck_list(name_list: &[SubjectName]) -> Vec<&'static str> {
	once(PARENT_DECK)
		.chain(name_list.iter().map(|name| name.deck))
		.collect()
}
