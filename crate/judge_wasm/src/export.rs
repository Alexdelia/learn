use judge::{
	Feedback, exact_feedback, list_feedback, name_feedback, number_feedback, share_feedback,
};

use crate::buffer::{allocate, output_len, output_pointer, set_output, slot_bytes};
use crate::clean_input::clean;
use crate::wire::encode;

const KIND_NAME: u32 = 0;
const KIND_LIST: u32 = 1;
const KIND_NUMBER: u32 = 2;
const KIND_EXACT: u32 = 3;
const KIND_SHARE: u32 = 4;
const TYPED: u32 = 0;
const EXPECTED: u32 = 1;
const VARIANT: u32 = 2;

#[unsafe(no_mangle)]
pub extern "C" fn input(slot: u32, len: u32) -> *mut u8 {
	allocate(slot, len)
}

#[unsafe(no_mangle)]
pub extern "C" fn judge(kind: u32) -> u32 {
	let feedback = feedback_of(kind);
	set_output(encode(&feedback).as_bytes());
	output_len()
}

#[unsafe(no_mangle)]
pub extern "C" fn output() -> *const u8 {
	output_pointer()
}

fn feedback_of(kind: u32) -> Feedback {
	let typed = clean(&slot_text(TYPED));
	let expected = clean(&slot_text(EXPECTED));
	match kind {
		KIND_NAME => name_of(&typed, &expected),
		KIND_LIST => list_feedback(&typed, &expected.split(',').collect::<Vec<_>>()),
		KIND_NUMBER => expected.trim().parse::<u64>().map_or_else(
			|_invalid| Feedback::unreadable(&typed),
			|real| number_feedback(&typed, real),
		),
		KIND_EXACT => exact_feedback(&typed, &expected),
		KIND_SHARE => expected.trim().parse::<u64>().map_or_else(
			|_invalid| Feedback::unreadable(&typed),
			|real| share_feedback(&typed, real),
		),
		_ => Feedback::unreadable(&typed),
	}
}

fn name_of(typed: &str, expected: &str) -> Feedback {
	let variant_list: Vec<String> = slot_text(VARIANT).split('\n').map(clean).collect();
	let variant_ref_list: Vec<&str> = variant_list.iter().map(String::as_str).collect();
	name_feedback(typed, expected, &variant_ref_list)
}

fn slot_text(slot: u32) -> String {
	String::from_utf8_lossy(&slot_bytes(slot)).into_owned()
}
