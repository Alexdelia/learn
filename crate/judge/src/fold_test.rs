use crate::fold::{fold, fold_letter};

#[test]
fn lowercases_and_strips_accent() {
	assert_eq!(fold("T\u{fc}rkiye"), "turkiye");
	assert_eq!(fold("C\u{d4}TE d'Ivoire"), "cote d'ivoire");
}

#[test]
fn trims_whitespace_and_trailing_comma() {
	assert_eq!(fold("  cote d'ivoire ,"), "cote d'ivoire");
}

#[test]
fn collapses_inner_whitespace() {
	assert_eq!(fold("cape \t  town"), "cape town");
}

#[test]
fn keeps_inner_comma() {
	assert_eq!(fold("a, b"), "a, b");
}

#[test]
fn folds_every_known_accent() {
	assert_eq!(
		fold("\u{e0}\u{e1}\u{e2}\u{e3}\u{e4}\u{e5}\u{101}"),
		"aaaaaaa"
	);
	assert_eq!(fold("\u{e7}\u{10d}\u{107}"), "ccc");
	assert_eq!(fold("\u{111}"), "d");
	assert_eq!(fold("\u{e8}\u{e9}\u{ea}\u{eb}\u{113}\u{11b}"), "eeeeee");
	assert_eq!(fold("\u{11f}"), "g");
	assert_eq!(fold("\u{ec}\u{ed}\u{ee}\u{ef}\u{12b}\u{131}"), "iiiiii");
	assert_eq!(fold("\u{142}"), "l");
	assert_eq!(fold("\u{f1}\u{144}"), "nn");
	assert_eq!(
		fold("\u{f2}\u{f3}\u{f4}\u{f5}\u{f6}\u{f8}\u{14d}\u{151}"),
		"oooooooo"
	);
	assert_eq!(fold("\u{159}"), "r");
	assert_eq!(fold("\u{161}\u{15b}\u{15f}\u{219}"), "ssss");
	assert_eq!(fold("\u{163}\u{21b}"), "tt");
	assert_eq!(fold("\u{f9}\u{fa}\u{fb}\u{fc}\u{16b}\u{171}"), "uuuuuu");
	assert_eq!(fold("\u{fd}\u{ff}"), "yy");
	assert_eq!(fold("\u{17e}\u{17a}\u{17c}"), "zzz");
}

#[test]
fn curly_apostrophe_becomes_straight() {
	assert_eq!(fold("cote d\u{2019}ivoire"), "cote d'ivoire");
}

#[test]
fn drops_combining_mark() {
	assert_eq!(fold("\u{130}stanbul"), "istanbul");
	assert_eq!(fold("e\u{301}"), "e");
}

#[test]
fn folds_letters_the_old_table_missed() {
	assert_eq!(fold("Chi\u{219}in\u{103}u"), "chisinau");
	assert_eq!(
		fold("\u{105}\u{119}\u{144}\u{10f}\u{148}\u{165}\u{16f}"),
		"aendntu"
	);
	assert_eq!(fold("\u{117}\u{12f}\u{173}\u{13a}\u{155}"), "eiulr");
}

#[test]
fn drops_modifier_letter_turned_comma() {
	assert_eq!(fold("Nuku\u{2bb}alofa"), "nukualofa");
}

#[test]
fn spells_letters_without_decomposition() {
	assert_eq!(fold("Stra\u{df}e"), "strasse");
	assert_eq!(fold("\u{e6}\u{f8}\u{142}\u{111}\u{131}"), "aeoldi");
}

#[test]
fn fold_letter_drops_accent() {
	assert_eq!(fold_letter('\u{fc}'), "u");
	assert_eq!(fold_letter('\u{130}'), "i");
}

#[test]
fn fold_letter_maps_without_decomposition() {
	assert_eq!(fold_letter('\u{df}'), "ss");
	assert_eq!(fold_letter('\u{2bb}'), "");
}

#[test]
fn fold_letter_lowercases() {
	assert_eq!(fold_letter('Q'), "q");
}
