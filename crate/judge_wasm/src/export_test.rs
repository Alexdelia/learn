use crate::buffer::{output_pointer, slot_bytes};
use crate::export::{input, judge, output};
use crate::test_support::{fill, output_bytes};

const NAME: u32 = 0;
const LIST: u32 = 1;
const NUMBER: u32 = 2;
const EXACT: u32 = 3;
const SHARE: u32 = 4;

fn wire(kind: u32) -> String {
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
fn name_official_is_right() {
	load("turkiye", "T\u{fc}rkiye", "Turkey");

	assert_eq!(wire(NAME), "item\tright\t\npiece\tsame\tturkiye");
}

#[test]
fn name_variant_is_noted_with_official() {
	load("Turkey", "T\u{fc}rkiye", "Turkey\nTurkiye2");

	assert_eq!(
		wire(NAME),
		"item\tvariant\t\npiece\tsame\tTurkey\nnote\tofficial: T\u{fc}rkiye"
	);
}

#[test]
fn name_typo_is_close_with_pieces() {
	load("Turkye", "T\u{fc}rkiye", "");

	assert_eq!(
		wire(NAME),
		"item\tclose\t\npiece\tsame\tTurk\npiece\tadded\ti\npiece\tsame\tye"
	);
}

#[test]
fn name_empty_is_missing_with_note() {
	load("  ", "T\u{fc}rkiye", "");

	assert_eq!(
		wire(NAME),
		"item\tmissing\t\npiece\tsame\tT\u{fc}rkiye\nnote\tno answer"
	);
}

#[test]
fn list_matches_comma_separated_expected() {
	load("france, spain", "Spain,France", "");

	assert_eq!(
		wire(LIST),
		"item\tright\t\npiece\tsame\tfrance\nitem\tright\t\npiece\tsame\tspain"
	);
}

#[test]
fn list_missing_item_is_listed() {
	load("france", "France,Spain", "");

	assert_eq!(
		wire(LIST),
		"item\tright\t\npiece\tsame\tfrance\nitem\tmissing\t\npiece\tsame\tSpain"
	);
}

#[test]
fn list_empty_answer_misses_shown_items() {
	load("", "Pretoria, Cape Town", "");

	assert_eq!(
		wire(LIST),
		"item\tmissing\t\npiece\tsame\tPretoria\nitem\tmissing\t\npiece\tsame\tCape Town\nnote\tno answer"
	);
}

#[test]
fn number_within_range_carries_scale() {
	load("70 M", "68400000", "");

	assert_eq!(
		wire(NUMBER),
		"item\tright\t68.4 M\npiece\tsame\t70 M\nscale\t2\t+2%\t15\t30\t45\ntick\t-30\t-30\ntick\t-15\t-15\ntick\t0\t0\ntick\t15\t+15\ntick\t30\t+30"
	);
}

#[test]
fn number_with_unparsable_expected_is_unreadable() {
	load("70 M", "many", "");

	assert_eq!(
		wire(NUMBER),
		"item\twrong\t\npiece\tremoved\t70 M\nnote\tunreadable"
	);
}

#[test]
fn exact_match_is_right() {
	load("fr", "FR", "");

	assert_eq!(wire(EXACT), "item\tright\t\npiece\tsame\tfr");
}

#[test]
fn exact_mismatch_shows_right_text() {
	load("FE", "FR", "");

	assert_eq!(wire(EXACT), "item\twrong\tFR\npiece\tremoved\tFE");
}

#[test]
fn share_exact_carries_pp_scale() {
	load("60", "60", "");

	assert_eq!(
		wire(SHARE),
		"item\tright\t60%\npiece\tsame\t60\nscale\t0\t0pp\t5\t10\t15\ntick\t-10\t-10\ntick\t-5\t-5\ntick\t0\t0\ntick\t5\t+5\ntick\t10\t+10"
	);
}

#[test]
fn share_with_unparsable_expected_is_unreadable() {
	load("50 %", "x", "");

	assert_eq!(
		wire(SHARE),
		"item\twrong\t\npiece\tremoved\t50 %\nnote\tunreadable"
	);
}

#[test]
fn unknown_kind_is_unreadable() {
	load("anything", "anything", "");

	assert_eq!(
		wire(9),
		"item\twrong\t\npiece\tremoved\tanything\nnote\tunreadable"
	);
}

#[test]
fn typed_tab_survives() {
	load("a\tb", "T\u{fc}rkiye", "");

	let text = wire(NAME);

	assert_eq!(text, "item\twrong\tT\u{fc}rkiye\npiece\tremoved\ta b");
	let field_count_list: Vec<usize> = text
		.split('\n')
		.map(|line| line.split('\t').count())
		.collect();
	assert_eq!(field_count_list, [3, 3]);
}

#[test]
fn lossy_utf8_still_encodes() {
	fill(0, &[0xff, 0xfe]);
	fill(1, b"T");
	fill(2, b"");

	assert_eq!(
		wire(NAME),
		"item\twrong\tT\npiece\tremoved\t\u{fffd}\u{fffd}"
	);
}

#[test]
fn variant_split_before_cleaning() {
	load("Turkey", "T\u{fc}rkiye", "Other\nTurkey");

	assert!(wire(NAME).starts_with("item\tvariant\t"));
}
