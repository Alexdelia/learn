use jiff::civil::Date;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Mastered {
	AddTag,
	Nothing,
	RemoveTag,
	WriteDate,
}

pub(crate) const fn reconcile(
	repo_date: Option<Date>,
	tagged: bool,
	was_mastered: bool,
) -> Mastered {
	match (repo_date.is_some(), tagged, was_mastered) {
		(true, false, _) => Mastered::AddTag,
		(false, true, true) => Mastered::RemoveTag,
		(false, true, false) => Mastered::WriteDate,
		(true, true, _) | (false, false, _) => Mastered::Nothing,
	}
}
