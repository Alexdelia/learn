extern crate alloc;

use alloc::collections::BTreeSet;

use item::picture_form_problem;

use crate::item::Item;
use crate::validate::validate;

pub(crate) fn item_problem_list(
	item: &Item,
	text: &str,
	dir_id: &str,
	file_set: &BTreeSet<String>,
) -> Vec<String> {
	let mut problem_list: Vec<String> = validate(item, dir_id, file_set)
		.iter()
		.map(ToString::to_string)
		.collect();
	problem_list.extend(picture_form_problem(text).map(|problem| problem.to_string()));
	problem_list
}
