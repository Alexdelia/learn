#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ItemOutcome {
	Recorded(i64),
	Removed,
}
