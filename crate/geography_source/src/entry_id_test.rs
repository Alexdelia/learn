use crate::entry_id::entry_id;

#[test]
fn folds_accents() {
	assert_eq!(entry_id("C\u{f4}te d'Ivoire"), "cote_d_ivoire");
	assert_eq!(entry_id("Cura\u{e7}ao"), "curacao");
	assert_eq!(
		entry_id("S\u{e3}o Tom\u{e9} and Pr\u{ed}ncipe"),
		"sao_tome_and_principe"
	);
}

#[test]
fn aland() {
	assert_eq!(entry_id("\u{c5}land"), "aland");
}

#[test]
fn punctuation_collapsed() {
	assert_eq!(
		entry_id("Bonaire, Sint Eustatius and Saba"),
		"bonaire_sint_eustatius_and_saba"
	);
	assert_eq!(entry_id("  --Guinea-Bissau!  "), "guinea_bissau");
}
