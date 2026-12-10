use crate::capital::Capital;
use crate::capital_role::CapitalRole;
use crate::capital_text::{city_field_list, line_list, typed};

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

#[test]
fn city_field_list_holds_first_three_cities() {
	assert_eq!(
		city_field_list(&south_africa()),
		[
			("capital_city_1".to_owned(), "Pretoria".to_owned()),
			("capital_city_2".to_owned(), "Cape Town".to_owned()),
			("capital_city_3".to_owned(), "Bloemfontein".to_owned()),
		]
	);
}

#[test]
fn city_field_list_leaves_missing_slot_empty() {
	assert_eq!(
		city_field_list(&[capital("Paris", CapitalRole::Official, None)]),
		[
			("capital_city_1".to_owned(), "Paris".to_owned()),
			("capital_city_2".to_owned(), String::new()),
			("capital_city_3".to_owned(), String::new()),
		]
	);
}
