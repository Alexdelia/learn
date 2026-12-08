use core::mem::take;

use crate::fold::fold;
use crate::typo::is_typo;
use crate::verdict::{Color, Verdict};

struct Entry {
	folded: String,
	shown: String,
}

#[must_use]
pub fn judge_list(typed: &str, expected_list: &[&str]) -> Verdict {
	let mut wrong_list = entry_list(typed.split(','));
	if wrong_list.is_empty() {
		return Verdict::no_answer();
	}
	let mut missing_list = entry_list(expected_list.iter().copied());
	let exact_list = pair_off(&mut missing_list, &mut wrong_list, |answer, expected| {
		answer == expected
	});
	let close_list = pair_off(&mut missing_list, &mut wrong_list, is_typo);
	let message = message(&missing_list, &wrong_list, &close_list);
	let color = if message.is_empty() {
		Color::Green
	} else if exact_list.is_empty() && close_list.is_empty() {
		Color::Red
	} else {
		Color::Orange
	};
	Verdict::new(color, &message)
}

fn message(missing_list: &[Entry], wrong_list: &[Entry], close_list: &[Entry]) -> String {
	[
		("missing", missing_list),
		("wrong", wrong_list),
		("close", close_list),
	]
	.into_iter()
	.filter(|&(_, group)| !group.is_empty())
	.map(|(label, group)| format!("{label}: {}", shown_list(group)))
	.collect::<Vec<_>>()
	.join(" | ")
}

fn entry_list<'item>(item_list: impl IntoIterator<Item = &'item str>) -> Vec<Entry> {
	item_list
		.into_iter()
		.map(|item| Entry {
			folded: fold(item),
			shown: String::from(item.trim()),
		})
		.filter(|entry| !entry.folded.is_empty())
		.collect()
}

fn pair_off(
	missing_list: &mut Vec<Entry>,
	wrong_list: &mut Vec<Entry>,
	is_match: fn(&str, &str) -> bool,
) -> Vec<Entry> {
	let mut matched_list = Vec::new();
	let mut remaining_list = Vec::new();
	for expected in take(missing_list) {
		match wrong_list
			.iter()
			.position(|typed| is_match(&typed.folded, &expected.folded))
		{
			Some(position) => {
				drop(wrong_list.remove(position));
				matched_list.push(expected);
			}
			None => remaining_list.push(expected),
		}
	}
	*missing_list = remaining_list;
	matched_list
}

fn shown_list(entry_list: &[Entry]) -> String {
	entry_list
		.iter()
		.map(|entry| entry.shown.as_str())
		.collect::<Vec<_>>()
		.join(", ")
}
