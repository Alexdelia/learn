use crate::entry_code::{ENTRY_ALPHA_2_LIST, is_entry_code};

#[test]
fn list_holds_249_iso_codes_and_kosovo() {
	assert_eq!(ENTRY_ALPHA_2_LIST.len(), 250);
	assert!(is_entry_code("XK"));
	assert!(is_entry_code("FR"));
}

#[test]
fn reserved_code_is_not_entry() {
	assert!(!is_entry_code("CQ"));
	assert!(!is_entry_code("AC"));
	assert!(!is_entry_code("EU"));
}

#[test]
fn list_sorted_without_duplicate() {
	let mut sorted = ENTRY_ALPHA_2_LIST.to_vec();
	sorted.sort_unstable();
	sorted.dedup();

	assert_eq!(sorted, ENTRY_ALPHA_2_LIST.to_vec());
}
