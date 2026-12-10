use crate::code::Code;
use crate::code_cue::field_list;

fn code(alpha_2: &str, alpha_3: &str, ioc: &str, tld: &[&str]) -> Code {
	Code {
		alpha_2: Some(alpha_2.to_owned()),
		alpha_3: Some(alpha_3.to_owned()),
		ioc: Some(ioc.to_owned()),
		phone: None,
		source: String::new(),
		tld_list: tld.iter().map(|text| (*text).to_owned()).collect(),
		vehicle: None,
	}
}

fn tld_cue(found: &Code) -> String {
	let [(name, text), _] = field_list(Some(found));
	assert_eq!(name, "tld_cue");
	text
}

fn ioc_cue(found: &Code) -> String {
	let [_, (name, text)] = field_list(Some(found));
	assert_eq!(name, "ioc_cue");
	text
}

#[test]
fn tld_cue_empty_when_matching_alpha_2() {
	assert_eq!(tld_cue(&code("FR", "FRA", "FRA", &[".fr"])), "");
}

#[test]
fn tld_cue_set_for_famous() {
	assert_eq!(tld_cue(&code("TV", "TUV", "TUV", &[".tv"])), ".tv");
}

#[test]
fn tld_cue_set_for_each_famous() {
	for (alpha_2, tld) in [("IO", ".io"), ("AI", ".ai"), ("ME", ".me"), ("UK", ".uk")] {
		assert_eq!(tld_cue(&code(alpha_2, "XXX", "XXX", &[tld])), tld);
	}
}

#[test]
fn tld_cue_set_when_different() {
	assert_eq!(tld_cue(&code("GB", "GBR", "GBR", &[".uk"])), ".uk");
}

#[test]
fn tld_cue_joins_every_tld_when_any_differs() {
	assert_eq!(
		tld_cue(&code("NO", "NOR", "NOR", &[".no", ".sj"])),
		".no, .sj"
	);
}

#[test]
fn tld_cue_set_without_alpha_2() {
	let mut found = code("FR", "FRA", "FRA", &[".fr"]);
	found.alpha_2 = None;

	assert_eq!(tld_cue(&found), ".fr");
}

#[test]
fn tld_cue_empty_without_tld() {
	assert_eq!(tld_cue(&code("FR", "FRA", "FRA", &[])), "");
}

#[test]
fn ioc_cue_empty_when_equal() {
	assert_eq!(ioc_cue(&code("FR", "FRA", "FRA", &[".fr"])), "");
}

#[test]
fn ioc_cue_set_when_different() {
	assert_eq!(ioc_cue(&code("DE", "DEU", "GER", &[".de"])), "GER");
}

#[test]
fn ioc_cue_set_without_alpha_3() {
	let mut found = code("DE", "DEU", "GER", &[".de"]);
	found.alpha_3 = None;

	assert_eq!(ioc_cue(&found), "GER");
}

#[test]
fn ioc_cue_empty_without_ioc() {
	let mut found = code("FR", "FRA", "FRA", &[".fr"]);
	found.ioc = None;

	assert_eq!(ioc_cue(&found), "");
}

#[test]
fn no_code_gives_empty_cues() {
	assert_eq!(
		field_list(None),
		[("tld_cue", String::new()), ("ioc_cue", String::new())]
	);
}
