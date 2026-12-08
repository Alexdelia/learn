use subject::SubjectName;

pub(crate) fn deck_list(name_list: &[SubjectName]) -> Vec<&'static str> {
	name_list.iter().map(|name| name.deck).collect()
}
