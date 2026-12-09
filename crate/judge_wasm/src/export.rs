use judge::{Color, Verdict, judge_exact, judge_list, judge_name, judge_number};

use crate::buffer::{allocate, output_len, output_pointer, set_output, slot_bytes};

const KIND_NAME: u32 = 0;
const KIND_LIST: u32 = 1;
const KIND_NUMBER: u32 = 2;
const KIND_EXACT: u32 = 3;
const TYPED: u32 = 0;
const EXPECTED: u32 = 1;
const VARIANT: u32 = 2;

#[unsafe(no_mangle)]
pub extern "C" fn input(slot: u32, len: u32) -> *mut u8 {
	allocate(slot, len)
}

#[unsafe(no_mangle)]
pub extern "C" fn judge(kind: u32) -> u32 {
	let verdict = verdict_of(kind);
	let text = format!("{}\t{}", color_word(verdict.color), verdict.message);
	set_output(text.as_bytes());
	output_len()
}

#[unsafe(no_mangle)]
pub extern "C" fn output() -> *const u8 {
	output_pointer()
}

fn verdict_of(kind: u32) -> Verdict {
	let typed = slot_text(TYPED);
	let expected = slot_text(EXPECTED);
	match kind {
		KIND_NAME => {
			let variant = slot_text(VARIANT);
			let variant_list: Vec<&str> = variant.split('\n').collect();
			judge_name(&typed, &expected, &variant_list)
		}
		KIND_LIST => judge_list(&typed, &expected.split(',').collect::<Vec<_>>()),
		KIND_NUMBER => expected.trim().parse::<u64>().map_or_else(
			|_invalid| Verdict::new(Color::Red, "unreadable"),
			|real| judge_number(&typed, real),
		),
		KIND_EXACT => judge_exact(&typed, &expected),
		_ => Verdict::new(Color::Red, "unreadable"),
	}
}

fn slot_text(slot: u32) -> String {
	String::from_utf8_lossy(&slot_bytes(slot)).into_owned()
}

const fn color_word(color: Color) -> &'static str {
	match color {
		Color::Green => "green",
		Color::Orange => "orange",
		Color::Red => "red",
	}
}
