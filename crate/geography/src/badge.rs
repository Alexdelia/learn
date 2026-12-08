use crate::item::Item;
use crate::kind::Kind;
use crate::recognition_text::count_phrase;
use crate::status::{Recognition, UnStatus};

const NAMED_LIMIT: usize = 3;

#[must_use]
pub fn badge(item: &Item) -> String {
	match item.kind {
		Kind::Country => country(item),
		Kind::Movement => movement(item),
		Kind::Territory => territory(item),
	}
}

fn country(item: &Item) -> String {
	match (item.un, item.recognition.as_ref()) {
		(UnStatus::Member, recognition) => member(recognition),
		(UnStatus::Observer, _) => "UN observer".to_owned(),
		(UnStatus::None, Some(recognition)) => count_phrase(recognition.count.value),
		(UnStatus::None, None) => "not a UN member".to_owned(),
	}
}

fn member(recognition: Option<&Recognition>) -> String {
	let refuser_list = recognition.map_or_default(|found| found.not_recognized_by.as_slice());
	if refuser_list.is_empty() {
		"UN member".to_owned()
	} else if refuser_list.len() <= NAMED_LIMIT {
		format!("UN member, not recognized by {}", refuser_list.join(", "))
	} else {
		format!("UN member, not recognized by {}", refuser_list.len())
	}
}

fn movement(item: &Item) -> String {
	if item.host_list.is_empty() {
		"movement".to_owned()
	} else {
		format!("movement: {}", item.host_list.join(", "))
	}
}

fn territory(item: &Item) -> String {
	item.controller.as_ref().map_or_else(
		|| "territory".to_owned(),
		|controller| format!("territory of {controller}"),
	)
}
