use crate::name_in_text::name_in_text;

#[test]
fn name_check_is_whole_word() {
	for (name, text, expected) in [
		("Iron", "IRON age", true),
		("Iron", "Ironclad", false),
		("Iron", "environment", false),
		("Stainless steel", "made of stainless steel.", true),
		("Gold", "gold-leaf", true),
		("Gold", "golden, then gold", true),
		("Gold", "", false),
	] {
		assert_eq!(name_in_text(name, text), expected, "{name} in {text}");
	}
}

#[test]
fn empty_name_is_never_found() {
	assert!(!name_in_text("", ""));
	assert!(!name_in_text("", "a b"));
}
