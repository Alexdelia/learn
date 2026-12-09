use crate::buffer::{output_pointer, slot_bytes};
use crate::export::{input, judge, output};
use crate::test_support::{fill, output_bytes};

const NAME: u32 = 0;
const LIST: u32 = 1;
const NUMBER: u32 = 2;
const EXACT: u32 = 3;

fn verdict(kind: u32) -> String {
	let len = judge(kind);
	let bytes = output_bytes();
	assert_eq!(usize::try_from(len).unwrap(), bytes.len());
	String::from_utf8(bytes).unwrap()
}

fn load(typed: &str, expected: &str, variant: &str) {
	fill(0, typed.as_bytes());
	fill(1, expected.as_bytes());
	fill(2, variant.as_bytes());
}

#[test]
fn input_gives_pointer_to_sized_buffer() {
	let pointer = input(0, 4);

	assert!(!pointer.is_null());
	assert_eq!(slot_bytes(0).len(), 4);
}

#[test]
fn input_of_unknown_slot_is_null() {
	assert!(input(7, 4).is_null());
}

#[test]
fn output_points_at_output_buffer() {
	let _len = judge(NAME);

	assert_eq!(output(), output_pointer());
}

#[test]
fn number_within_range_is_green_with_gap() {
	load("70 M", "68400000", "");

	assert_eq!(verdict(NUMBER), "green\toff +2%");
}

#[test]
fn number_far_off_is_red() {
	load("10M", "68400000", "");

	assert_eq!(verdict(NUMBER), "red\toff -85%");
}

#[test]
fn number_with_unparsable_expected_is_unreadable() {
	load("70 M", "many", "");

	assert_eq!(verdict(NUMBER), "red\tunreadable");
}

#[test]
fn number_with_unknown_unit_is_unreadable() {
	load("68 millions", "68400000", "");

	assert_eq!(verdict(NUMBER), "red\tunreadable");
}

#[test]
fn name_official_is_green() {
	load("turkiye", "T\u{fc}rkiye", "Turkey");

	assert_eq!(verdict(NAME), "green\t");
}

#[test]
fn name_variant_is_orange_with_official() {
	load("Turkey", "T\u{fc}rkiye", "Turkey\nTurkiye2");

	assert_eq!(verdict(NAME), "orange\tvariant, official is T\u{fc}rkiye");
}

#[test]
fn name_typo_is_orange_close() {
	load("Turkye", "T\u{fc}rkiye", "");

	assert_eq!(verdict(NAME), "orange\tclose: T\u{fc}rkiye");
}

#[test]
fn name_empty_is_red_no_answer() {
	load("  ", "T\u{fc}rkiye", "");

	assert_eq!(verdict(NAME), "red\tno answer");
}

#[test]
fn list_matches_comma_separated_expected() {
	load("france, spain", "Spain,France", "");

	assert_eq!(verdict(LIST), "green\t");
}

#[test]
fn list_missing_item_is_orange() {
	load("france", "France,Spain", "");

	assert_eq!(verdict(LIST), "orange\tmissing: Spain");
}

#[test]
fn list_none_is_red() {
	load("peru", "France,Spain", "");

	assert_eq!(verdict(LIST), "red\tmissing: France, Spain | wrong: peru");
}

#[test]
fn unknown_kind_is_red_unreadable() {
	load("anything", "anything", "");

	assert_eq!(verdict(9), "red\tunreadable");
}

#[test]
fn invalid_utf8_input_is_read_lossily() {
	fill(0, &[0xff, 0xfe]);
	fill(1, b"T");
	fill(2, b"");

	assert_eq!(verdict(NAME), "red\t");
}

#[test]
fn kind_three_is_exact() {
	load("fr", "FR", "");
	assert_eq!(verdict(EXACT), "green\t");

	load("FE", "FR", "");
	assert_eq!(verdict(EXACT), "red\tFR");
}
