use anki::Flag;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FlagMove {
	Keep,
	Pull,
	Push,
}

pub(crate) fn reconcile_flag(
	repo: Option<Flag>,
	anki: Option<Flag>,
	seen: Option<Flag>,
) -> FlagMove {
	if anki == repo {
		FlagMove::Keep
	} else if anki != seen {
		FlagMove::Pull
	} else {
		FlagMove::Push
	}
}
