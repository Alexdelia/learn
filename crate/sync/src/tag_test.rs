use crate::tag::has_tag;

fn tag_list() -> Vec<String> {
	vec!["Ytterby".to_owned(), "W\u{f6}hler".to_owned()]
}

#[test]
fn exact_tag_is_held() {
	assert!(has_tag(&tag_list(), "Ytterby"));
}

#[test]
fn case_difference_is_held() {
	assert!(has_tag(&tag_list(), "ytterby"));
}

#[test]
fn non_ascii_case_difference_is_held() {
	assert!(has_tag(&tag_list(), "w\u{d6}hler"));
}

#[test]
fn absent_tag_is_not_held() {
	assert!(!has_tag(&tag_list(), "metal"));
}
