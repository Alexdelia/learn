use core::mem::take;

use crate::feedback::{Feedback, Item, Mark};
use crate::fold::fold;
use crate::letter_diff::letter_diff;
use crate::shown_text::shown_text;
use crate::typo::is_typo;

enum Outcome {
	Close(String),
	Exact,
	Unmatched,
}

struct Typed {
	folded: String,
	outcome: Outcome,
	shown: String,
}

struct Expected {
	folded: String,
	shown: String,
}

#[must_use]
pub fn list_feedback(typed: &str, expected_list: &[&str]) -> Feedback {
	let mut typed_list = typed_list(typed);
	let mut missing_list = expected_list_of(expected_list);
	if typed_list.is_empty() {
		let shown_list: Vec<&str> = missing_list
			.iter()
			.map(|expected| expected.shown.as_str())
			.collect();
		return Feedback::no_answer(&shown_list);
	}
	pair_off(
		&mut missing_list,
		&mut typed_list,
		|answer, expected| answer == expected,
		|_| Outcome::Exact,
	);
	pair_off(&mut missing_list, &mut typed_list, is_typo, Outcome::Close);
	Feedback {
		item_list: typed_list
			.into_iter()
			.map(typed_item)
			.chain(
				missing_list
					.iter()
					.map(|expected| Item::missing(&expected.shown)),
			)
			.collect(),
		note: None,
		scale: None,
	}
}

fn typed_list(typed: &str) -> Vec<Typed> {
	typed
		.split(',')
		.map(|item| Typed {
			folded: fold(item),
			outcome: Outcome::Unmatched,
			shown: shown_text(item),
		})
		.filter(|item| !item.folded.is_empty())
		.collect()
}

fn expected_list_of(expected_list: &[&str]) -> Vec<Expected> {
	expected_list
		.iter()
		.map(|item| Expected {
			folded: fold(item),
			shown: shown_text(item),
		})
		.filter(|item| !item.folded.is_empty())
		.collect()
}

fn pair_off(
	missing_list: &mut Vec<Expected>,
	typed_list: &mut [Typed],
	is_match: fn(&str, &str) -> bool,
	outcome: fn(String) -> Outcome,
) {
	let mut remaining_list = Vec::new();
	for expected in take(missing_list) {
		match typed_list.iter_mut().find(|typed| {
			matches!(typed.outcome, Outcome::Unmatched) && is_match(&typed.folded, &expected.folded)
		}) {
			Some(typed) => typed.outcome = outcome(expected.shown),
			None => remaining_list.push(expected),
		}
	}
	*missing_list = remaining_list;
}

fn typed_item(typed: Typed) -> Item {
	match typed.outcome {
		Outcome::Exact => Item::typed(Mark::Right, &typed.shown),
		Outcome::Close(expected) => Item {
			mark: Mark::Close,
			piece_list: letter_diff(&typed.shown, &expected),
			right: None,
		},
		Outcome::Unmatched => Item::struck(&typed.shown, None),
	}
}
