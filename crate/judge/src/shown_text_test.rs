use crate::shown_text::shown_text;

#[test]
fn trims_commas_and_spaces() {
	assert_eq!(shown_text("  France ,"), "France");
}

#[test]
fn collapses_inner_spaces() {
	assert_eq!(shown_text("Cote   d'Ivoire"), "Cote d'Ivoire");
}
