use anki::Flag;

use crate::flag::{FlagMove, reconcile_flag};

#[test]
fn same_on_both_sides_keeps() {
	assert_eq!(
		reconcile_flag(Some(Flag::Red), Some(Flag::Red), None),
		FlagMove::Keep
	);
	assert_eq!(
		reconcile_flag(Some(Flag::Red), Some(Flag::Red), Some(Flag::Blue)),
		FlagMove::Keep
	);
}

#[test]
fn changed_in_anki_pulls() {
	assert_eq!(reconcile_flag(None, Some(Flag::Red), None), FlagMove::Pull);
	assert_eq!(
		reconcile_flag(Some(Flag::Red), None, Some(Flag::Red)),
		FlagMove::Pull
	);
}

#[test]
fn both_changed_anki_wins() {
	assert_eq!(
		reconcile_flag(Some(Flag::Green), Some(Flag::Blue), Some(Flag::Red)),
		FlagMove::Pull
	);
}

#[test]
fn changed_in_repo_pushes() {
	assert_eq!(reconcile_flag(Some(Flag::Red), None, None), FlagMove::Push);
	assert_eq!(
		reconcile_flag(None, Some(Flag::Red), Some(Flag::Red)),
		FlagMove::Push
	);
	assert_eq!(
		reconcile_flag(Some(Flag::Green), Some(Flag::Red), Some(Flag::Red)),
		FlagMove::Push
	);
}

#[test]
fn no_flag_anywhere_keeps() {
	assert_eq!(reconcile_flag(None, None, None), FlagMove::Keep);
	assert_eq!(reconcile_flag(None, None, Some(Flag::Red)), FlagMove::Keep);
}
