use crate::code::Code;
use crate::code_text::field_list;

fn norway() -> Code {
	Code {
		alpha_2: Some("NO".to_owned()),
		alpha_3: Some("NOR".to_owned()),
		ioc: Some("NOR".to_owned()),
		phone: Some("+47".to_owned()),
		source: "https://www.wikidata.org/wiki/Q20".to_owned(),
		tld_list: vec![".no".to_owned(), ".sj".to_owned()],
		vehicle: Some("N".to_owned()),
	}
}

#[test]
fn field_list_names_every_part_in_order() {
	assert_eq!(
		field_list(Some(&norway())),
		[
			("alpha_2", "NO".to_owned()),
			("alpha_3", "NOR".to_owned()),
			("tld", ".no, .sj".to_owned()),
			("ioc", "NOR".to_owned()),
			("phone", "+47".to_owned()),
			("vehicle", "N".to_owned()),
			(
				"code_source",
				"https://www.wikidata.org/wiki/Q20".to_owned()
			),
		]
	);
}

#[test]
fn absent_part_is_empty() {
	let mut partial = norway();
	partial.ioc = None;
	partial.vehicle = None;

	let [_, _, _, ioc, _, vehicle, _] = field_list(Some(&partial));

	assert_eq!(ioc, ("ioc", String::new()));
	assert_eq!(vehicle, ("vehicle", String::new()));
}

#[test]
fn no_code_gives_empty_fields() {
	for (name, text) in field_list(None) {
		assert_eq!(text, "", "{name}");
	}
}
