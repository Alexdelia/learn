use crate::tag::{has_tag, is_item_tag};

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

#[test]
fn mastered_is_not_an_item_tag_in_any_case() {
	assert!(!is_item_tag("mastered"));
	assert!(!is_item_tag("Mastered"));
	assert!(is_item_tag("metal"));
}

#[test]
fn todo_is_not_an_item_tag_in_any_case() {
	assert!(!is_item_tag("todo"));
	assert!(!is_item_tag("Todo"));
	assert!(is_item_tag("metal"));
}
