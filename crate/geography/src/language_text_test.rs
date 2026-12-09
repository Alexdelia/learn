use crate::language::Language;
use crate::language_text::{field_list, line_list, typed};
use crate::share::Share;
use crate::spoken_language::SpokenLanguage;

fn spoken(name: &str, tenth: u16, source: &str) -> SpokenLanguage {
	SpokenLanguage {
		name: name.to_owned(),
		share: Share::from_tenth(tenth),
		source: source.to_owned(),
		year: 2021,
	}
}

fn owned(name_list: &[&str]) -> Vec<String> {
	name_list.iter().map(|&name| name.to_owned()).collect()
}

fn france() -> Language {
	Language {
		minority_list: owned(&["Breton"]),
		official_list: owned(&["French"]),
		second_list: owned(&["English"]),
		source: "https://law?a=1&b=2".to_owned(),
		spoken_list: vec![
			spoken("Arabic", 40, "https://census"),
			spoken("French", 875, "https://census"),
		],
	}
}

#[test]
fn typed_keeps_ten_percent_and_minority() {
	assert_eq!(typed(&france()), "French, Breton");
}

#[test]
fn typed_keeps_exactly_ten_percent_spoken() {
	let language = Language {
		spoken_list: vec![spoken("Kurdish", 100, ""), spoken("Azeri", 99, "")],
		..Language::default()
	};

	assert_eq!(typed(&language), "Kurdish");
}

#[test]
fn dedup_official_and_spoken() {
	let language = Language {
		minority_list: owned(&["Catalan", "Basque"]),
		official_list: owned(&["Spanish"]),
		spoken_list: vec![spoken("Spanish", 740, ""), spoken("Catalan", 170, "")],
		..Language::default()
	};

	assert_eq!(typed(&language), "Spanish, Catalan, Basque");
}

#[test]
fn line_list_puts_typed_first_then_rest() {
	assert_eq!(
		line_list(&france()),
		[
			"French 87.5% (2021) \u{b7} official",
			"Breton \u{b7} minority",
			"Arabic 4.0% (2021)",
			"English \u{b7} second",
		]
	);
}

#[test]
fn line_joins_every_status_of_one_language() {
	let language = Language {
		official_list: owned(&["English", "Hindi"]),
		second_list: owned(&["English"]),
		..Language::default()
	};

	assert_eq!(
		line_list(&language),
		[
			"English \u{b7} official \u{b7} second",
			"Hindi \u{b7} official"
		]
	);
}

#[test]
fn field_list_escapes_and_dedups_source() {
	assert_eq!(
		field_list(&france()),
		[
			(
				"language",
				"French 87.5% (2021) \u{b7} official\nBreton \u{b7} minority\nArabic 4.0% (2021)\nEnglish \u{b7} second"
					.to_owned()
			),
			("language_typed", "French, Breton".to_owned()),
			(
				"language_source",
				"https://law?a=1&amp;b=2\nhttps://census".to_owned()
			),
		]
	);
}

#[test]
fn no_language_gives_empty_field() {
	assert_eq!(
		field_list(&Language::default()),
		[
			("language", String::new()),
			("language_typed", String::new()),
			("language_source", String::new()),
		]
	);
}
