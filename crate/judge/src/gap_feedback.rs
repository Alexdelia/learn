use crate::feedback::{Feedback, Item};
use crate::scale::{mark, scale};
use crate::shown_text::shown_text;

#[derive(Clone, Copy)]
pub(crate) struct Limit {
	pub close: u8,
	pub unit: &'static str,
	pub wrong: u8,
}

pub(crate) fn gap_feedback(typed: &str, right: &str, found: Option<i64>, limit: Limit) -> Feedback {
	let shown = shown_text(typed);
	let Some(gap) = found else {
		return Feedback::item(Item::struck(&shown, Some(right))).with_note("unreadable");
	};
	Feedback {
		item_list: vec![Item {
			right: Some(String::from(right)),
			..Item::typed(mark(gap, limit.close, limit.wrong), &shown)
		}],
		note: None,
		scale: Some(scale(gap, limit.close, limit.wrong, limit.unit)),
	}
}
