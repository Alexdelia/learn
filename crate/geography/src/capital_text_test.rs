use crate::capital::Capital;
use crate::capital_role::CapitalRole;
use crate::capital_text::{line_list, typed};

fn capital(city: &str, role: CapitalRole, note: Option<&str>) -> Capital {
	Capital {
		city: city.to_owned(),
		note: note.map(str::to_owned),
		role,
	}
}

fn south_africa() -> Vec<Capital> {
	vec![
		capital("Pretoria", CapitalRole::Executive, None),
		capital("Cape Town", CapitalRole::Legislative, None),
		capital(
			"Bloemfontein",
			CapitalRole::Judicial,
			Some("seat of the court"),
		),
		capital("Jerusalem", CapitalRole::Official, Some("disputed")),
	]
}

#[test]
fn line_list_names_role_and_note() {
	assert_eq!(
		line_list(&south_africa()),
		"Pretoria (executive)\nCape Town (legislative)\nBloemfontein (judicial): seat of the court\nJerusalem: disputed"
	);
}

#[test]
fn official_capital_without_note_is_the_bare_city() {
	assert_eq!(
		line_list(&[capital("Paris", CapitalRole::Official, None)]),
		"Paris"
	);
}

#[test]
fn typed_joins_cities_only() {
	assert_eq!(
		typed(&south_africa()),
		"Pretoria, Cape Town, Bloemfontein, Jerusalem"
	);
}

#[test]
fn no_capital_gives_empty_text() {
	assert_eq!(line_list(&[]), "");
	assert_eq!(typed(&[]), "");
}
