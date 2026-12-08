use crate::typo::is_typo;

#[test]
fn one_substitution_is_typo() {
	assert!(is_typo("bloemfontain", "bloemfontein"));
}

#[test]
fn one_missing_letter_is_typo() {
	assert!(is_typo("pretora", "pretoria"));
}

#[test]
fn one_extra_letter_is_typo() {
	assert!(is_typo("pretoriaa", "pretoria"));
}

#[test]
fn two_letters_off_is_typo() {
	assert!(is_typo("pretaria", "pretoria") && is_typo("pretri", "pretoria"));
}

#[test]
fn three_letters_off_is_not_typo() {
	assert!(!is_typo("pretxxxa", "pretoria"));
}

#[test]
fn identical_is_not_typo() {
	assert!(!is_typo("pretoria", "pretoria"));
}

#[test]
fn expected_under_five_letters_is_never_typo() {
	assert!(!is_typo("peri", "peru"));
	assert!(!is_typo("pe", "peru"));
	assert!(is_typo("pari", "paris"));
	assert!(!is_typo("d'orx", "d'ori"));
}

#[test]
fn empty_typed_is_not_typo() {
	assert!(!is_typo("", "ab"));
	assert!(!is_typo("ab", ""));
}
